// Realtime dispatch blueprint (Go)
//
// Business problem: a dispatch desk assigns jobs to drivers across zones. The
// board must update live as jobs change over WebSocket, zone load must be
// counted correctly when several dispatchers assign at once, and a job that
// runs late must be moved back to the pool without someone watching a screen.
//
// It replaces: Kafka (the change stream), Pusher (live board updates), Redis
// (the zone counters) and Temporal (the scheduled reroute).
//
// What it does, end to end:
//  1. Creates two collections with strict schemas: jobs and zones.
//  2. Saves a stored API function that assigns a job and increments the zone
//     counter atomically, and a sweep function that reroutes late jobs.
//  3. Subscribes to the jobs collection over WebSocket so the board receives
//     every change as it happens.
//  4. Assigns jobs, including a concurrent burst into one zone, and checks the
//     counter against the number of assignments.
//  5. Creates a schedule that runs the sweep every minute. This example runs
//     the sweep once by hand instead of waiting for the next tick, then deletes
//     the schedule.
//  6. Removes everything it created.
//
// Run it against your instance (set API_BASE_URL and API_BASE_KEY in the
// environment or in a .env file in examples/go):
//
//	cd examples/go && go run client_blueprint_realtime_dispatch_wss.go
package main

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"log"
	"net/http"
	"os"
	"slices"
	"sync"
	"time"

	ekodb "github.com/ekoDB/ekodb-client-go"
	"github.com/gorilla/websocket"
	"github.com/joho/godotenv"
)

const (
	defaultBaseURL = "http://localhost:8080"
	defaultWSURL   = "ws://localhost:8080"
	defaultAPIKey  = "a-test-api-key-from-ekodb-0123456789"

	jobsCollection   = "blueprint_dispatch_jobs_go"
	zonesCollection  = "blueprint_dispatch_zones_go"
	lateAfterMinutes = 30
	liveTimeout      = 10 * time.Second
)

var runID = fmt.Sprintf("%d_%d", os.Getpid(), time.Now().UnixMilli())

// mutationNotification is one live update pushed over the WebSocket.
type mutationNotification struct {
	Type    string `json:"type"`
	Payload struct {
		Event      string   `json:"event"`
		Collection string   `json:"collection"`
		RecordIDs  []string `json:"record_ids"`
	} `json:"payload"`
}

// liveUpdate is the outcome of waiting for one notification.
type liveUpdate struct {
	notification mutationNotification
	err          error
}

// assignFunction is a stored API function: assigns a job to a driver and bumps
// the zone counter. Both writes happen on the server, so concurrent assignments
// do not lose increments.
func assignFunction(label string) ekodb.UserFunction {
	return ekodb.UserFunction{
		Label: label,
		Name:  "Assign a job and count it in its zone",
		Parameters: map[string]ekodb.ParameterDefinition{
			"zone_id": {Required: true},
			"job_id":  {Required: true},
			"driver":  {Required: true},
		},
		Functions: []ekodb.FunctionStageConfig{
			// The Go SDK has no typed Increment helper yet; see ekoDB/ekodb-client-go#148.
			rawStage("Increment", map[string]interface{}{
				"collection":    zonesCollection,
				"record_id":     "{{zone_id}}",
				"field":         "active_jobs",
				"by":            1,
				"bypass_ripple": false,
			}),
			ekodb.StageUpdateById(jobsCollection, "{{job_id}}", map[string]interface{}{"status": "assigned", "driver": "{{driver}}"}, false, nil),
			ekodb.StageReturn(map[string]interface{}{"status": "assigned"}, 200),
		},
	}
}

// sweepFunction is a stored API function, run on a schedule: moves every
// assigned job that is running late back to the pool. The update fires a
// mutation for each job, so the subscribed board sees the reroute live.
func sweepFunction(label string) ekodb.UserFunction {
	return ekodb.UserFunction{
		Label:      label,
		Name:       "Reroute late assigned jobs to the pool",
		Parameters: map[string]ekodb.ParameterDefinition{},
		Functions: []ekodb.FunctionStageConfig{
			ekodb.StageUpdate(jobsCollection, map[string]interface{}{
				"type": "Logical",
				"content": map[string]interface{}{
					"operator": "And",
					"expressions": []interface{}{
						map[string]interface{}{
							"type":    "Condition",
							"content": map[string]interface{}{"field": "eta_minutes", "operator": "Gt", "value": lateAfterMinutes},
						},
						map[string]interface{}{
							"type":    "Condition",
							"content": map[string]interface{}{"field": "status", "operator": "Eq", "value": "assigned"},
						},
					},
				},
			}, map[string]interface{}{"status": "rerouted", "driver": "pool"}, false, nil),
			ekodb.StageReturn(map[string]interface{}{"status": "swept"}, 200),
		},
	}
}

// rawStage builds a stage from the server's stage name and its fields, for a
// stage that has no typed helper in this SDK.
func rawStage(stage string, data map[string]interface{}) ekodb.FunctionStageConfig {
	return ekodb.FunctionStageConfig{Stage: stage, Data: data}
}

// fetchToken exchanges the API key for a bearer token, for the WebSocket connection.
func fetchToken(baseURL, apiKey string) (string, error) {
	body, err := json.Marshal(map[string]string{"api_key": apiKey})
	if err != nil {
		return "", err
	}
	resp, err := http.Post(baseURL+"/api/auth/token", "application/json", bytes.NewReader(body))
	if err != nil {
		return "", fmt.Errorf("auth failed: %w", err)
	}
	defer resp.Body.Close()
	if resp.StatusCode >= 300 {
		return "", fmt.Errorf("auth failed: HTTP %d", resp.StatusCode)
	}

	var result struct {
		Token string `json:"token"`
	}
	if err := json.NewDecoder(resp.Body).Decode(&result); err != nil {
		return "", fmt.Errorf("decode auth response: %w", err)
	}
	if result.Token == "" {
		return "", errors.New("auth response did not contain a token")
	}
	return result.Token, nil
}

// readNotifications forwards every mutation notification from the socket until
// the connection closes. Live updates arrive on this stream, so a caller can
// wait for one specific change.
func readNotifications(conn *websocket.Conn, out chan<- mutationNotification) {
	for {
		var msg mutationNotification
		if err := conn.ReadJSON(&msg); err != nil {
			return
		}
		if msg.Type == "MutationNotification" {
			out <- msg
		}
	}
}

// awaitMutation starts waiting for the first notification that matches. It is
// called before the action that causes the change, so the update cannot be missed.
func awaitMutation(notifications <-chan mutationNotification, match func(mutationNotification) bool) <-chan liveUpdate {
	done := make(chan liveUpdate, 1)
	go func() {
		timeout := time.After(liveTimeout)
		for {
			select {
			case n := <-notifications:
				if match(n) {
					done <- liveUpdate{notification: n}
					return
				}
			case <-timeout:
				done <- liveUpdate{err: errors.New("timed out waiting for a live update")}
				return
			}
		}
	}()
	return done
}

func run() (runErr error) {
	fmt.Print("=== Realtime Dispatch Blueprint (Go) ===\n\n")

	if err := godotenv.Load(); err != nil {
		log.Println("No .env file found, using defaults")
	}
	baseURL := getenv("API_BASE_URL", defaultBaseURL)
	wsURL := getenv("WS_BASE_URL", defaultWSURL)
	apiKey := getenv("API_BASE_KEY", defaultAPIKey)

	client, err := ekodb.NewClient(baseURL, apiKey)
	if err != nil {
		return err
	}

	assignLabel := "blueprint_dispatch_assign_go_" + runID
	sweepLabel := "blueprint_dispatch_sweep_go_" + runID
	labels := []string{assignLabel, sweepLabel}
	var scheduleID string
	var conn *websocket.Conn
	subscribed := false
	defer func() {
		if scheduleID != "" {
			if err := client.DeleteSchedule(scheduleID); err != nil {
				runErr = errors.Join(runErr, fmt.Errorf("delete schedule %s: %w", scheduleID, err))
			}
		}
		for _, label := range labels {
			if err := client.DeleteUserFunction(label); err != nil {
				runErr = errors.Join(runErr, fmt.Errorf("delete function %s: %w", label, err))
			}
		}
		if conn != nil {
			if subscribed {
				if err := conn.WriteJSON(map[string]interface{}{
					"type":    "Unsubscribe",
					"payload": map[string]interface{}{"collection": jobsCollection},
				}); err != nil {
					runErr = errors.Join(runErr, fmt.Errorf("unsubscribe: %w", err))
				}
			}
			if err := conn.Close(); err != nil {
				runErr = errors.Join(runErr, fmt.Errorf("close websocket: %w", err))
			}
		}
		for _, name := range []string{jobsCollection, zonesCollection} {
			if err := client.DeleteCollection(name); err != nil {
				runErr = errors.Join(runErr, fmt.Errorf("delete collection %s: %w", name, err))
			}
		}
	}()

	fmt.Println("--- 1. Collections with strict schemas ---")
	jobSchema := ekodb.NewSchemaBuilder().
		AddField("code", ekodb.NewFieldTypeSchemaBuilder("String").Required().Unique().Build()).
		AddField("zone", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("status", ekodb.NewFieldTypeSchemaBuilder("String").Required().
			Enums([]interface{}{"queued", "assigned", "rerouted", "done"}).Build()).
		AddField("driver", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("eta_minutes", ekodb.NewFieldTypeSchemaBuilder("Integer").Required().Range(0, 1440).Build()).
		Build()
	zoneSchema := ekodb.NewSchemaBuilder().
		AddField("zone", ekodb.NewFieldTypeSchemaBuilder("String").Required().Unique().Build()).
		AddField("active_jobs", ekodb.NewFieldTypeSchemaBuilder("Integer").Required().Range(0, 100000).Build()).
		AddField("capacity", ekodb.NewFieldTypeSchemaBuilder("Integer").Required().Range(0, 400).Build()).
		Build()
	if err := client.CreateCollection(jobsCollection, jobSchema); err != nil {
		return err
	}
	if err := client.CreateCollection(zonesCollection, zoneSchema); err != nil {
		return err
	}
	zoneIDs := map[string]string{}
	for _, zone := range []string{"north", "south"} {
		record, err := client.Insert(zonesCollection, ekodb.Record{
			"zone":        zone,
			"active_jobs": 0,
			"capacity":    100,
		})
		if err != nil {
			return err
		}
		zoneIDs[zone] = ekodb.GetStringValue(record["id"])
	}
	fmt.Print("Zones ready: north, south.\n\n")

	fmt.Println("--- 2. Subscribe to live job changes over WebSocket ---")
	token, err := fetchToken(baseURL, apiKey)
	if err != nil {
		return err
	}
	header := http.Header{}
	header.Set("Authorization", "Bearer "+token)
	conn, _, err = websocket.DefaultDialer.Dial(wsURL+"/api/ws", header)
	if err != nil {
		return fmt.Errorf("websocket connection failed: %w", err)
	}
	if err := conn.WriteJSON(map[string]interface{}{
		"type":    "Subscribe",
		"payload": map[string]interface{}{"collection": jobsCollection},
	}); err != nil {
		return fmt.Errorf("websocket subscribe request failed: %w", err)
	}
	var ack map[string]interface{}
	if err := conn.ReadJSON(&ack); err != nil {
		return fmt.Errorf("websocket subscribe response read failed: %w", err)
	}
	subscribed = true
	notifications := make(chan mutationNotification, 64)
	go readNotifications(conn, notifications)
	fmt.Print("Subscribed to the jobs collection.\n\n")

	fmt.Println("--- 3. Save the assign and sweep functions ---")
	if _, err := client.SaveUserFunction(assignFunction(assignLabel)); err != nil {
		return err
	}
	if _, err := client.SaveUserFunction(sweepFunction(sweepLabel)); err != nil {
		return err
	}
	fmt.Print("Saved assign and sweep functions.\n\n")

	fmt.Println("--- 4. Assign jobs and watch the board update ---")
	late, err := client.Insert(jobsCollection, ekodb.Record{
		"code":        "DL-" + runID + "-1",
		"zone":        "north",
		"status":      "queued",
		"driver":      "unassigned",
		"eta_minutes": 45,
	})
	if err != nil {
		return err
	}
	onTime, err := client.Insert(jobsCollection, ekodb.Record{
		"code":        "DL-" + runID + "-2",
		"zone":        "south",
		"status":      "queued",
		"driver":      "unassigned",
		"eta_minutes": 10,
	})
	if err != nil {
		return err
	}
	lateID := ekodb.GetStringValue(late["id"])
	onTimeID := ekodb.GetStringValue(onTime["id"])

	// Match the update, not the insert that created the job.
	liveLate := awaitMutation(notifications, func(n mutationNotification) bool {
		return n.Payload.Event == "update" && slices.Contains(n.Payload.RecordIDs, lateID)
	})
	if _, err := client.CallFunction(assignLabel, map[string]interface{}{
		"zone_id": zoneIDs["north"],
		"job_id":  lateID,
		"driver":  "driver-7",
	}); err != nil {
		return err
	}
	update := <-liveLate
	if update.err != nil {
		return update.err
	}
	fmt.Printf("Live update received for the late job (%s).\n", update.notification.Payload.Event)

	fmt.Println("\n--- 5. Concurrent assignments keep the zone counter exact ---")
	burstA, err := client.Insert(jobsCollection, ekodb.Record{
		"code":        "DL-" + runID + "-3",
		"zone":        "north",
		"status":      "queued",
		"driver":      "unassigned",
		"eta_minutes": 5,
	})
	if err != nil {
		return err
	}
	burstB, err := client.Insert(jobsCollection, ekodb.Record{
		"code":        "DL-" + runID + "-4",
		"zone":        "north",
		"status":      "queued",
		"driver":      "unassigned",
		"eta_minutes": 8,
	})
	if err != nil {
		return err
	}
	calls := []struct {
		zone, job, driver string
	}{
		{"north", ekodb.GetStringValue(burstA["id"]), "driver-8"},
		{"north", ekodb.GetStringValue(burstB["id"]), "driver-9"},
		{"south", onTimeID, "driver-10"},
	}
	var wg sync.WaitGroup
	callErrs := make([]error, len(calls))
	for i, c := range calls {
		wg.Add(1)
		go func() {
			defer wg.Done()
			_, callErrs[i] = client.CallFunction(assignLabel, map[string]interface{}{
				"zone_id": zoneIDs[c.zone],
				"job_id":  c.job,
				"driver":  c.driver,
			})
		}()
	}
	wg.Wait()
	if err := errors.Join(callErrs...); err != nil {
		return err
	}

	north, err := client.FindByID(zonesCollection, zoneIDs["north"])
	if err != nil {
		return err
	}
	south, err := client.FindByID(zonesCollection, zoneIDs["south"])
	if err != nil {
		return err
	}
	northJobs, northOK := ekodb.GetIntValue(north["active_jobs"])
	southJobs, southOK := ekodb.GetIntValue(south["active_jobs"])
	fmt.Printf("Zone counters after the burst: north %v, south %v\n", north["active_jobs"], south["active_jobs"])
	if !northOK || !southOK || northJobs != 3 || southJobs != 1 {
		return fmt.Errorf("expected north 3 and south 1, got north %v and south %v", north["active_jobs"], south["active_jobs"])
	}

	fmt.Println("\n--- 6. Scheduled sweep reroutes the late job ---")
	schedule, err := client.CreateSchedule(map[string]interface{}{
		"name":            "blueprint_dispatch_sweep_" + runID,
		"function_label":  sweepLabel,
		"cron_expression": "0 * * * * *",
		"enabled":         true,
	})
	if err != nil {
		return err
	}
	scheduleID = ekodb.GetStringValue(schedule["id"])
	fmt.Printf("Schedule created (every minute): %s\n", scheduleID)

	rerouted := awaitMutation(notifications, func(n mutationNotification) bool {
		return n.Payload.Event == "update" && slices.Contains(n.Payload.RecordIDs, lateID)
	})
	if _, err := client.CallFunction(sweepLabel, nil); err != nil {
		return err
	}
	moved := <-rerouted
	if moved.err != nil {
		return moved.err
	}
	lateJob, err := client.FindByID(jobsCollection, lateID)
	if err != nil {
		return err
	}
	status := ekodb.GetStringValue(lateJob["status"])
	driver := ekodb.GetStringValue(lateJob["driver"])
	fmt.Printf("Sweep ran (%s). Late job is now %s, driver %s.\n", moved.notification.Payload.Event, status, driver)
	if status != "rerouted" || driver != "pool" {
		return fmt.Errorf("late job was not rerouted: %v", lateJob)
	}

	fmt.Println("\nBlueprint complete.")
	return nil
}

func main() {
	if err := run(); err != nil {
		fmt.Fprintln(os.Stderr, "Blueprint failed:", err)
		os.Exit(1)
	}
}

func getenv(key, fallback string) string {
	if v := os.Getenv(key); v != "" {
		return v
	}
	return fallback
}

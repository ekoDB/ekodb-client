// Business command center blueprint (Go)
//
// Business problem: an operations lead needs executive KPIs (budget burn,
// delivery rate and team capacity, by region) and a short written brief,
// served from a cache, without stitching together a relational database, a
// cache, an API server, an LLM orchestration layer and a cron runner.
//
// It replaces: Postgres (records and schemas), Redis (the KPI cache), Express
// (the KPI endpoint), LangChain (the brief) and Cron (the periodic refresh).
//
// What it does, end to end:
//  1. Creates two collections with strict schemas and seeds them.
//  2. Saves two stored functions that compute the KPIs with group stages.
//  3. Caches the KPI snapshot in the key-value store. The Go SDK's KVSet takes
//     no TTL yet (ekoDB/ekodb-client-go#148), so the entry expires after the
//     instance's default key TTL, one hour unless the instance sets another.
//  4. Asks the native AI chat for a short executive brief from the snapshot.
//  5. Removes everything it created.
//
// The stored functions do the aggregation on the server. The ratios (burn
// percentage, delivery percentage, capacity percentage) are derived from those
// sums in this client, because the group stage returns sums and counts.
//
// Run it against your instance (set API_BASE_URL and API_BASE_KEY in the
// environment or in a .env file in examples/go):
//
//	cd examples/go && go run client_blueprint_business_command_center.go
package main

import (
	"encoding/json"
	"errors"
	"fmt"
	"log"
	"math"
	"os"
	"sort"
	"strings"
	"time"

	ekodb "github.com/ekoDB/ekodb-client-go"
	"github.com/joho/godotenv"
)

const (
	defaultBaseURL = "http://localhost:8080"
	defaultAPIKey  = "a-test-api-key-from-ekodb-0123456789"

	projectsCollection = "blueprint_cc_projects_go"
	teamCollection     = "blueprint_cc_team_go"
	cacheKey           = "blueprint_cc_kpi_snapshot_go"
)

var regions = []interface{}{"emea", "amer", "apac"}

var runID = fmt.Sprintf("%d_%d", os.Getpid(), time.Now().UnixMilli())

var projectSeed = []ekodb.Record{
	{"name": "Ledger migration", "region": "emea", "status": "on_track", "budget": 420000, "spent": 260000, "delivered_tasks": 34, "planned_tasks": 40},
	{"name": "Checkout rebuild", "region": "emea", "status": "at_risk", "budget": 180000, "spent": 171000, "delivered_tasks": 12, "planned_tasks": 30},
	{"name": "Partner portal", "region": "amer", "status": "on_track", "budget": 300000, "spent": 120000, "delivered_tasks": 22, "planned_tasks": 25},
	{"name": "Data platform", "region": "apac", "status": "done", "budget": 250000, "spent": 248000, "delivered_tasks": 50, "planned_tasks": 50},
}

var teamSeed = []ekodb.Record{
	{"name": "Platform A", "region": "emea", "capacity_hours": 320, "allocated_hours": 300},
	{"name": "Platform B", "region": "amer", "capacity_hours": 280, "allocated_hours": 150},
	{"name": "Platform C", "region": "apac", "capacity_hours": 200, "allocated_hours": 190},
}

type regionKPI struct {
	Region        string  `json:"region"`
	Projects      int     `json:"projects"`
	BudgetBurnPct float64 `json:"budget_burn_pct"`
	DeliveryPct   float64 `json:"delivery_pct"`
	CapacityPct   float64 `json:"capacity_pct"`
}

type snapshot struct {
	Regions []regionKPI `json:"regions"`
}

// budgetByRegionFunction is a stored function: budget, spend and delivery
// totals for each region. The group stage sums the project fields on the server.
func budgetByRegionFunction(label string) ekodb.UserFunction {
	return ekodb.UserFunction{
		Label:      label,
		Name:       "Budget and delivery totals by region",
		Parameters: map[string]ekodb.ParameterDefinition{},
		Functions: []ekodb.FunctionStageConfig{
			ekodb.StageFindAll(projectsCollection),
			ekodb.StageGroup([]string{"region"}, []ekodb.GroupFunctionConfig{
				{OutputField: "projects", Operation: "Count"},
				{OutputField: "total_budget", Operation: "Sum", InputField: strPtr("budget")},
				{OutputField: "total_spent", Operation: "Sum", InputField: strPtr("spent")},
				{OutputField: "delivered_tasks", Operation: "Sum", InputField: strPtr("delivered_tasks")},
				{OutputField: "planned_tasks", Operation: "Sum", InputField: strPtr("planned_tasks")},
			}),
		},
	}
}

// teamCapacityFunction is a stored function: hours allocated against capacity
// for each region.
func teamCapacityFunction(label string) ekodb.UserFunction {
	return ekodb.UserFunction{
		Label:      label,
		Name:       "Team capacity totals by region",
		Parameters: map[string]ekodb.ParameterDefinition{},
		Functions: []ekodb.FunctionStageConfig{
			ekodb.StageFindAll(teamCollection),
			ekodb.StageGroup([]string{"region"}, []ekodb.GroupFunctionConfig{
				{OutputField: "people", Operation: "Count"},
				{OutputField: "capacity_hours", Operation: "Sum", InputField: strPtr("capacity_hours")},
				{OutputField: "allocated_hours", Operation: "Sum", InputField: strPtr("allocated_hours")},
			}),
		},
	}
}

// percent returns part as a percentage of whole, rounded to one decimal place.
func percent(part, whole float64) float64 {
	if whole <= 0 {
		return 0
	}
	return math.Round(part/whole*1000) / 10
}

// number reads a numeric record field, returning zero when it is absent.
func number(value interface{}) float64 {
	if n, ok := ekodb.GetIntValue(value); ok {
		return float64(n)
	}
	return ekodb.GetFloatValue(value)
}

// buildSnapshot runs both stored functions and derives the per-region percentages.
func buildSnapshot(client *ekodb.Client, budgetLabel, capacityLabel string) (snapshot, error) {
	budgetResult, err := client.CallFunction(budgetLabel, nil)
	if err != nil {
		return snapshot{}, err
	}
	capacityResult, err := client.CallFunction(capacityLabel, nil)
	if err != nil {
		return snapshot{}, err
	}

	capacityByRegion := make(map[string]ekodb.Record, len(capacityResult.Records))
	for _, row := range capacityResult.Records {
		capacityByRegion[ekodb.GetStringValue(row["region"])] = row
	}

	kpis := make([]regionKPI, 0, len(budgetResult.Records))
	for _, row := range budgetResult.Records {
		region := ekodb.GetStringValue(row["region"])
		capacity := capacityByRegion[region]
		kpis = append(kpis, regionKPI{
			Region:        region,
			Projects:      int(number(row["projects"])),
			BudgetBurnPct: percent(number(row["total_spent"]), number(row["total_budget"])),
			DeliveryPct:   percent(number(row["delivered_tasks"]), number(row["planned_tasks"])),
			CapacityPct:   percent(number(capacity["allocated_hours"]), number(capacity["capacity_hours"])),
		})
	}
	sort.Slice(kpis, func(i, j int) bool { return kpis[i].Region < kpis[j].Region })
	return snapshot{Regions: kpis}, nil
}

func run() (runErr error) {
	fmt.Print("=== Business Command Center Blueprint (Go) ===\n\n")

	if err := godotenv.Load(); err != nil {
		log.Println("No .env file found, using defaults")
	}
	baseURL := getenv("API_BASE_URL", defaultBaseURL)
	apiKey := getenv("API_BASE_KEY", defaultAPIKey)

	client, err := ekodb.NewClient(baseURL, apiKey)
	if err != nil {
		return err
	}

	budgetLabel := "blueprint_cc_budget_by_region_go_" + runID
	capacityLabel := "blueprint_cc_team_capacity_go_" + runID
	functionLabels := []string{budgetLabel, capacityLabel}
	var chatID string
	defer func() {
		if chatID != "" {
			if err := client.DeleteChatSession(chatID); err != nil {
				runErr = errors.Join(runErr, fmt.Errorf("delete chat session: %w", err))
			}
		}
		for _, label := range functionLabels {
			if err := client.DeleteUserFunction(label); err != nil {
				runErr = errors.Join(runErr, fmt.Errorf("delete function %s: %w", label, err))
			}
		}
		if err := client.KVDelete(cacheKey); err != nil {
			runErr = errors.Join(runErr, fmt.Errorf("delete cache key %s: %w", cacheKey, err))
		}
		for _, name := range []string{projectsCollection, teamCollection} {
			if err := client.DeleteCollection(name); err != nil {
				runErr = errors.Join(runErr, fmt.Errorf("delete collection %s: %w", name, err))
			}
		}
	}()

	fmt.Println("--- 1. Collections with strict schemas ---")
	projectSchema := ekodb.NewSchemaBuilder().
		AddField("name", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("region", ekodb.NewFieldTypeSchemaBuilder("String").Required().Enums(regions).Build()).
		AddField("status", ekodb.NewFieldTypeSchemaBuilder("String").Required().
			Enums([]interface{}{"on_track", "at_risk", "done"}).Build()).
		AddField("budget", ekodb.NewFieldTypeSchemaBuilder("Float").Required().Range(0, 100000000).Build()).
		AddField("spent", ekodb.NewFieldTypeSchemaBuilder("Float").Required().Range(0, 100000000).Build()).
		AddField("delivered_tasks", ekodb.NewFieldTypeSchemaBuilder("Integer").Required().Range(0, 1000000).Build()).
		AddField("planned_tasks", ekodb.NewFieldTypeSchemaBuilder("Integer").Required().Range(0, 1000000).Build()).
		Build()
	teamSchema := ekodb.NewSchemaBuilder().
		AddField("name", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("region", ekodb.NewFieldTypeSchemaBuilder("String").Required().Enums(regions).Build()).
		AddField("capacity_hours", ekodb.NewFieldTypeSchemaBuilder("Integer").Required().Range(0, 400).Build()).
		AddField("allocated_hours", ekodb.NewFieldTypeSchemaBuilder("Integer").Required().Range(0, 400).Build()).
		Build()
	if err := client.CreateCollection(projectsCollection, projectSchema); err != nil {
		return err
	}
	if err := client.CreateCollection(teamCollection, teamSchema); err != nil {
		return err
	}
	for _, project := range projectSeed {
		if _, err := client.Insert(projectsCollection, project); err != nil {
			return err
		}
	}
	for _, member := range teamSeed {
		if _, err := client.Insert(teamCollection, member); err != nil {
			return err
		}
	}
	fmt.Printf("Seeded %d projects and %d team records.\n\n", len(projectSeed), len(teamSeed))

	fmt.Println("--- 2. Stored functions compute the KPIs ---")
	if _, err := client.SaveUserFunction(budgetByRegionFunction(budgetLabel)); err != nil {
		return err
	}
	if _, err := client.SaveUserFunction(teamCapacityFunction(capacityLabel)); err != nil {
		return err
	}

	var kpis snapshot
	cached, err := client.KVExists(cacheKey)
	if err != nil {
		return err
	}
	if cached {
		fmt.Print("Cache hit: serving the KPI snapshot from the key-value store.\n\n")
		value, err := client.KVGet(cacheKey)
		if err != nil {
			return err
		}
		raw, err := json.Marshal(value)
		if err != nil {
			return err
		}
		if err := json.Unmarshal(raw, &kpis); err != nil {
			return err
		}
	} else {
		fmt.Println("Cache miss: computing the KPI snapshot from the functions.")
		kpis, err = buildSnapshot(client, budgetLabel, capacityLabel)
		if err != nil {
			return err
		}
		// KVSet takes no TTL yet (ekoDB/ekodb-client-go#148), so this entry
		// expires after the instance's default key TTL, one hour by default.
		// A TTL argument is tracked in ekoDB/ekodb-client-go#148.
		if err := client.KVSet(cacheKey, kpis); err != nil {
			return err
		}
		fmt.Print("Cached the KPI snapshot.\n\n")
	}

	if len(kpis.Regions) != len(regions) {
		return fmt.Errorf("expected KPIs for %d regions, got %d", len(regions), len(kpis.Regions))
	}
	for _, kpi := range kpis.Regions {
		fmt.Printf("%s: %d projects, burn %g%%, delivery %g%%, capacity %g%%\n",
			strings.ToUpper(kpi.Region), kpi.Projects, kpi.BudgetBurnPct, kpi.DeliveryPct, kpi.CapacityPct)
	}

	fmt.Println("\n--- 3. Native AI chat writes the executive brief ---")
	llmModel := "gpt-6-luna"
	maxTokens := int32(4096)
	systemPrompt := "You write short executive briefs. Use only the figures you are given."
	session, err := client.CreateChatSession(ekodb.CreateChatSessionRequest{
		Collections:  []ekodb.CollectionConfig{{CollectionName: projectsCollection, Fields: []interface{}{}}},
		LLMProvider:  "openai",
		LLMModel:     &llmModel,
		MaxTokens:    &maxTokens,
		SystemPrompt: &systemPrompt,
	})
	if err != nil {
		return err
	}
	chatID = session.ChatID

	kpiJSON, err := json.Marshal(kpis)
	if err != nil {
		return err
	}
	response, err := client.ChatMessage(chatID, ekodb.ChatMessageRequest{
		Message: fmt.Sprintf("Write a three-sentence brief for an operations lead from these KPIs: %s", kpiJSON),
	})
	if err != nil {
		return err
	}
	fmt.Println(strings.Join(response.Responses, "\n"))

	fmt.Println("\nBlueprint complete.")
	return nil
}

func main() {
	if err := run(); err != nil {
		fmt.Fprintln(os.Stderr, "Blueprint failed:", err)
		os.Exit(1)
	}
}

// strPtr returns a pointer to s, for optional string fields.
func strPtr(s string) *string {
	return &s
}

func getenv(key, fallback string) string {
	if v := os.Getenv(key); v != "" {
		return v
	}
	return fallback
}

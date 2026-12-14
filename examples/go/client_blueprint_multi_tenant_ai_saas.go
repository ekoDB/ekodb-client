// Multi-tenant AI SaaS blueprint (Go)
//
// Business problem: a support product serves several tenants from one
// platform. Each tenant's tickets must stay isolated, searches must be
// rate-limited per tenant and user, every action must leave an audit trail,
// and a refund must not move money until a second person has approved it.
//
// It replaces: Postgres (tenant data), Pinecone (vector search), Redis (the
// rate-limit counters), BullMQ (the refund job queue) and Sentry (the audit
// trail).
//
// What it does, end to end:
//  1. Creates one collection per tenant, so each tenant's tickets are isolated
//     by collection, and seeds it with embedded ticket text.
//  2. Saves a stored API function that rate-limits searches per tenant and
//     user with a KV-backed counter and writes the audit row. Searches call it
//     first.
//  3. Runs a hybrid full-text and vector search inside one tenant's collection.
//  4. Drives refunds through an approval state machine:
//     requested -> approved -> refunded, or requested -> rejected.
//  5. Executes an approved refund through a stored function guarded by an
//     idempotency claim, so a repeated call cannot refund twice.
//  6. Removes everything it created.
//
// About the approval gate: the Go SDK has no server-side approval API,
// so the approval workflow is an application-level state machine in this file.
// This file checks each transition: a requester cannot approve their own refund,
// and only an approved refund can be executed. Those checks are a read followed
// by a write, so they assume one operator at a time. A deployment with several
// approvers racing on the same refund needs a conditional update on the server.
// The money-moving step is the only server-side effect, and its idempotency
// claim is what stops a double refund.
//
// Run it against your instance (set API_BASE_URL and API_BASE_KEY in the
// environment or in a .env file in examples/go):
//
//	cd examples/go && go run client_blueprint_multi_tenant_ai_saas.go
package main

import (
	"errors"
	"fmt"
	"os"
	"time"

	ekodb "github.com/ekoDB/ekodb-client-go"
	"github.com/joho/godotenv"
)

const (
	defaultBaseURL = "http://localhost:8080"
	defaultAPIKey  = "a-test-api-key-from-ekodb-0123456789"

	refundsCollection = "blueprint_saas_refunds_go"
	auditCollection   = "blueprint_saas_audit_go"
	embedModel        = "text-embedding-3-small"
	rateLimit         = 5
	rateWindowSecs    = 60
)

var runID = fmt.Sprintf("%d_%d", os.Getpid(), time.Now().UnixMilli())

var tenants = []string{"acme", "globex"}

// transitions lists the allowed refund moves. Anything else is refused before any write.
var transitions = map[string][]string{
	"requested": {"approved", "rejected"},
	"approved":  {"refunded"},
	"rejected":  {},
	"refunded":  {},
}

type ticket struct {
	title string
	body  string
}

var tickets = map[string][]ticket{
	"acme": {
		{title: "Invoice export fails", body: "CSV export of invoices times out for accounts with many invoices"},
		{title: "Password reset email", body: "Reset emails arrive without the sign-in link"},
	},
	"globex": {
		{title: "Export timeout", body: "Large report exports time out before the download starts"},
		{title: "Billing address change", body: "Changing the billing address does not update future invoices"},
	},
}

func ticketCollection(tenant string) string {
	return "blueprint_saas_tickets_" + tenant + "_go"
}

// searchGateFunction is a stored API function: per-tenant, per-user search gate.
// The KV-backed rate limit counts calls in a fixed window. Over the limit it
// returns 429 without writing anything; under it, it writes the audit row and
// returns 200.
func searchGateFunction(label string) ekodb.UserFunction {
	return ekodb.UserFunction{
		Label: label,
		Name:  "Tenant search gate",
		Parameters: map[string]ekodb.ParameterDefinition{
			"tenant_id": {Required: true},
			"user_id":   {Required: true},
		},
		Functions: []ekodb.FunctionStageConfig{
			ekodb.StageRateLimit(fmt.Sprintf("blueprint:saas:%s:search:{{tenant_id}}:{{user_id}}", runID),
				rateLimit, rateWindowSecs, "rl", "skip"),
			ekodb.StageIf(
				ekodb.FunctionCondition{Type: "FieldEquals", Field: "rl.allowed", FieldValue: false},
				[]ekodb.FunctionStageConfig{
					ekodb.StageReturn(map[string]interface{}{"status": "rate_limited"}, 429),
				},
				[]ekodb.FunctionStageConfig{
					ekodb.StageInsert(auditCollection, map[string]interface{}{
						"tenant_id": "{{tenant_id}}",
						"actor":     "{{user_id}}",
						"action":    "search",
						"target":    "tickets",
					}, false, nil),
					ekodb.StageReturn(map[string]interface{}{"status": "allowed"}, 200),
				},
			),
		},
	}
}

// refundExecuteFunction is a stored API function that moves money. The
// idempotency claim is keyed on the refund id, so only the first call executes;
// a repeat returns 409.
func refundExecuteFunction(label string) ekodb.UserFunction {
	return ekodb.UserFunction{
		Label: label,
		Name:  "Execute an approved refund once",
		Parameters: map[string]ekodb.ParameterDefinition{
			"refund_id": {Required: true},
			"tenant_id": {Required: true},
			"actor":     {Required: true},
		},
		Functions: []ekodb.FunctionStageConfig{
			ekodb.StageIdempotencyClaim(fmt.Sprintf("blueprint:saas:%s:refund:{{refund_id}}", runID), 86400, "claim"),
			ekodb.StageIf(
				ekodb.FunctionCondition{Type: "FieldEquals", Field: "claim.claimed", FieldValue: false},
				[]ekodb.FunctionStageConfig{
					ekodb.StageReturn(map[string]interface{}{"status": "already_executed"}, 409),
				},
				[]ekodb.FunctionStageConfig{
					ekodb.StageUpdateById(refundsCollection, "{{refund_id}}", map[string]interface{}{"status": "refunded", "decided_by": "{{actor}}"}, false, nil),
					ekodb.StageInsert(auditCollection, map[string]interface{}{
						"tenant_id": "{{tenant_id}}",
						"actor":     "{{actor}}",
						"action":    "refund_executed",
						"target":    "{{refund_id}}",
					}, false, nil),
					ekodb.StageReturn(map[string]interface{}{"status": "refunded"}, 200),
				},
			),
		},
	}
}

// hasStatus reports whether err is an SDK HTTP error with the given status.
func hasStatus(err error, code int) bool {
	if code == 429 {
		var rlErr *ekodb.RateLimitError
		if errors.As(err, &rlErr) {
			return true
		}
	}
	var httpErr *ekodb.HTTPError
	return errors.As(err, &httpErr) && httpErr.StatusCode == code
}

func canTransition(from, next string) bool {
	for _, allowed := range transitions[from] {
		if allowed == next {
			return true
		}
	}
	return false
}

// transitionRefund moves a refund to next after checking the state machine and
// the approval rule, then records who decided and writes the audit row.
func transitionRefund(client *ekodb.Client, refundID, next, actor string) error {
	current, err := client.FindByID(refundsCollection, refundID)
	if err != nil {
		return err
	}
	from := ekodb.GetStringValue(current["status"])
	if !canTransition(from, next) {
		return fmt.Errorf("refund %s: cannot move from %s to %s", refundID, from, next)
	}
	if next == "approved" && actor == ekodb.GetStringValue(current["requested_by"]) {
		return fmt.Errorf("refund %s: the requester cannot approve it", refundID)
	}
	if _, err := client.Update(refundsCollection, refundID, ekodb.Record{"status": next, "decided_by": actor}); err != nil {
		return err
	}
	_, err = client.Insert(auditCollection, ekodb.Record{
		"tenant_id": ekodb.GetStringValue(current["tenant_id"]),
		"actor":     actor,
		"action":    "refund_" + next,
		"target":    refundID,
	})
	return err
}

// executeRefund runs a refund only from the approved state, then through the stored function.
func executeRefund(client *ekodb.Client, executeLabel, refundID, actor string) error {
	current, err := client.FindByID(refundsCollection, refundID)
	if err != nil {
		return err
	}
	if status := ekodb.GetStringValue(current["status"]); status != "approved" {
		return fmt.Errorf("refund %s: only an approved refund can execute", refundID)
	}
	_, err = client.CallFunction(executeLabel, map[string]interface{}{
		"refund_id": refundID,
		"tenant_id": ekodb.GetStringValue(current["tenant_id"]),
		"actor":     actor,
	})
	return err
}

// expectRefused runs an action that the state machine must refuse, and reports the refusal.
func expectRefused(description string, action func() error) error {
	err := action()
	if err == nil {
		return fmt.Errorf("expected the action to be refused: %s", description)
	}
	fmt.Printf("Refused (%s): %v\n", description, err)
	return nil
}

func run() (runErr error) {
	fmt.Print("=== Multi-tenant AI SaaS Blueprint (Go) ===\n\n")

	if err := godotenv.Load(); err != nil {
		fmt.Println("No .env file found, using defaults")
	}
	client, err := ekodb.NewClientWithConfig(ekodb.ClientConfig{
		BaseURL:     getenv("API_BASE_URL", defaultBaseURL),
		APIKey:      getenv("API_BASE_KEY", defaultAPIKey),
		ShouldRetry: false,
	})
	if err != nil {
		return err
	}

	gateLabel := "bp_gate_go_" + runID
	executeLabel := "bp_refund_go_" + runID
	labels := []string{gateLabel, executeLabel}
	collections := []string{}
	for _, tenant := range tenants {
		collections = append(collections, ticketCollection(tenant))
	}
	collections = append(collections, refundsCollection, auditCollection)
	defer func() {
		for _, label := range labels {
			if err := client.DeleteUserFunction(label); err != nil {
				runErr = errors.Join(runErr, fmt.Errorf("delete function %s: %w", label, err))
			}
		}
		for _, name := range collections {
			if err := client.DeleteCollection(name); err != nil {
				runErr = errors.Join(runErr, fmt.Errorf("delete collection %s: %w", name, err))
			}
		}
	}()

	fmt.Println("--- 1. Tenant-scoped collections with embedded tickets ---")
	for _, tenant := range tenants {
		ticketSchema := ekodb.NewSchemaBuilder().
			AddField("tenant_id", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
			AddField("title", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
			AddField("body", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
			AddField("embedding", ekodb.NewFieldTypeSchemaBuilder("Vector").Required().Build()).
			Build()
		if err := client.CreateCollection(ticketCollection(tenant), ticketSchema); err != nil {
			return err
		}
		for _, t := range tickets[tenant] {
			embedding, err := client.Embed(t.title+". "+t.body, embedModel)
			if err != nil {
				return err
			}
			if _, err := client.Insert(ticketCollection(tenant), ekodb.Record{
				"tenant_id": tenant,
				"title":     t.title,
				"body":      t.body,
				"embedding": ekodb.FieldVector(embedding),
			}); err != nil {
				return err
			}
		}
		fmt.Printf("%s: %d tickets embedded.\n", tenant, len(tickets[tenant]))
	}
	refundSchema := ekodb.NewSchemaBuilder().
		AddField("tenant_id", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("amount", ekodb.NewFieldTypeSchemaBuilder("Float").Required().Range(0, 1000000).Build()).
		AddField("reason", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("status", ekodb.NewFieldTypeSchemaBuilder("String").Required().
			Enums([]interface{}{"requested", "approved", "rejected", "refunded"}).Build()).
		AddField("requested_by", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("decided_by", ekodb.NewFieldTypeSchemaBuilder("String").Build()).
		Build()
	auditSchema := ekodb.NewSchemaBuilder().
		AddField("tenant_id", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("actor", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("action", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("target", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		Build()
	if err := client.CreateCollection(refundsCollection, refundSchema); err != nil {
		return err
	}
	if err := client.CreateCollection(auditCollection, auditSchema); err != nil {
		return err
	}
	fmt.Println()

	fmt.Println("--- 2. Stored gate rate-limits searches per tenant and user ---")
	if _, err := client.SaveUserFunction(searchGateFunction(gateLabel)); err != nil {
		return err
	}
	if _, err := client.SaveUserFunction(refundExecuteFunction(executeLabel)); err != nil {
		return err
	}
	allowed := 0
	limited := 0
	for i := 0; i < rateLimit+1; i++ {
		_, err := client.CallFunction(gateLabel, map[string]interface{}{
			"tenant_id": "acme",
			"user_id":   "agent-7",
		})
		switch {
		case err == nil:
			allowed++
		case hasStatus(err, 429):
			limited++
		default:
			return err
		}
	}
	fmt.Printf("Calls allowed: %d, rate limited: %d\n", allowed, limited)
	if allowed != rateLimit || limited != 1 {
		return fmt.Errorf("expected %d allowed and 1 limited call", rateLimit)
	}

	// A different user has a fresh budget; this is the search the blueprint keeps.
	if _, err := client.CallFunction(gateLabel, map[string]interface{}{
		"tenant_id": "acme",
		"user_id":   "agent-8",
	}); err != nil {
		return err
	}
	queryText := "export fails"
	queryVector, err := client.Embed(queryText, embedModel)
	if err != nil {
		return err
	}
	hits, err := client.HybridSearch(ticketCollection("acme"), queryText, queryVector, 3)
	if err != nil {
		return err
	}
	for _, hit := range hits {
		if ekodb.GetStringValue(hit["tenant_id"]) != "acme" {
			return errors.New("search returned another tenant's tickets")
		}
	}
	fmt.Printf("Hybrid search \"%s\" in acme: %d hits\n", queryText, len(hits))
	for _, hit := range hits {
		fmt.Printf("  - %s\n", ekodb.GetStringValue(hit["title"]))
	}
	fmt.Println()

	fmt.Println("--- 3. Refund approval state machine ---")
	refund, err := client.Insert(refundsCollection, ekodb.Record{
		"tenant_id":    "acme",
		"amount":       120,
		"reason":       "duplicate charge",
		"status":       "requested",
		"requested_by": "agent-8",
	})
	if err != nil {
		return err
	}
	refundID := ekodb.GetStringValue(refund["id"])

	if err := expectRefused("execute before approval", func() error {
		return executeRefund(client, executeLabel, refundID, "agent-8")
	}); err != nil {
		return err
	}
	if err := expectRefused("self-approval", func() error {
		return transitionRefund(client, refundID, "approved", "agent-8")
	}); err != nil {
		return err
	}
	if err := transitionRefund(client, refundID, "approved", "lead-3"); err != nil {
		return err
	}
	fmt.Println("Approved by lead-3 (not the requester).")

	fmt.Println("\n--- 4. Idempotent execution ---")
	if err := executeRefund(client, executeLabel, refundID, "lead-3"); err != nil {
		return err
	}
	fmt.Println("Refund executed.")
	_, err = client.CallFunction(executeLabel, map[string]interface{}{
		"refund_id": refundID,
		"tenant_id": "acme",
		"actor":     "lead-3",
	})
	switch {
	case err == nil:
		return errors.New("a repeated execution was not refused")
	case hasStatus(err, 409):
		fmt.Println("Repeated execution refused by the stored guard (409).")
	default:
		return err
	}

	second, err := client.Insert(refundsCollection, ekodb.Record{
		"tenant_id":    "globex",
		"amount":       40,
		"reason":       "wrong plan",
		"status":       "requested",
		"requested_by": "agent-9",
	})
	if err != nil {
		return err
	}
	secondID := ekodb.GetStringValue(second["id"])
	if err := transitionRefund(client, secondID, "rejected", "lead-3"); err != nil {
		return err
	}
	if err := expectRefused("approve after rejection", func() error {
		return transitionRefund(client, secondID, "approved", "lead-4")
	}); err != nil {
		return err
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

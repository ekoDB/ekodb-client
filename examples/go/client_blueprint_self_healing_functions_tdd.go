// Self-healing functions blueprint, test-first promotion (Go)
//
// Business problem: an order intake function must not reach production with a
// changed contract. Every stored function ships with its own fixtures and a
// test function. A run checks each fixture against the function, logs what it
// observed, and promotes the function only when every case matches its
// expectation. A failing case blocks promotion, and the log says which case
// broke, so the next change is verified before it is promoted again.
//
// It replaces: Express (the endpoint), Prisma (the fixtures and test data),
// Redis (the promotion state), Airflow (the test run) and Datadog (the
// failure log).
//
// What "self-healing" means here, precisely: a regression is detected before
// promotion and blocks it, and the failure is recorded where the next run can
// read it. The example does not rewrite a broken function on its own. Repair is
// a function update, after which the next run has to pass before the function is
// promoted again.
//
// What it does, end to end:
//  1. Creates the orders, fixture, test-log and promotion collections.
//  2. Saves the target stored function (order intake) and its coupled test
//     function, test_<target>, which calls the target with fixture inputs.
//  3. Runs a suite with one deliberately wrong expectation. The harness logs
//     the mismatch and blocks promotion. This shows the gate working.
//  4. Runs the correct suite. Every case matches and the function is promoted.
//  5. Removes everything it created.
//
// Expected statuses: 201 means the test function accepted the case (the target
// ran); 400 means the input was refused before anything ran.
//
// Run it against your instance (set API_BASE_URL and API_BASE_KEY in the
// environment or in a .env file in examples/go):
//
//	cd examples/go && go run client_blueprint_self_healing_functions_tdd.go
package main

import (
	"errors"
	"fmt"
	"os"
	"strings"
	"time"

	ekodb "github.com/ekoDB/ekodb-client-go"
	"github.com/joho/godotenv"
)

const (
	defaultBaseURL = "http://localhost:8080"
	defaultAPIKey  = "a-test-api-key-from-ekodb-0123456789"

	ordersCollection   = "blueprint_tdd_orders_go"
	testLogsCollection = "blueprint_tdd_function_test_logs_go"
	registryCollection = "blueprint_tdd_registry_go"
)

var runID = fmt.Sprintf("%d_%d", os.Getpid(), time.Now().UnixMilli())

// fixture is one test case: the inputs to send and the status it must produce.
type fixture struct {
	caseName       string
	sku            string
	quantity       *int
	expectedStatus int
}

// goodSuite holds the correct expectations: the valid order is accepted, the
// order without quantity is refused.
func goodSuite() []fixture {
	return []fixture{
		{caseName: "valid_order", sku: "SKU-100", quantity: intPtr(3), expectedStatus: 201},
		{caseName: "missing_quantity", sku: "SKU-101", expectedStatus: 400},
	}
}

// badSuite has the same cases, but one expectation is wrong, so the gate must block.
func badSuite() []fixture {
	return append(goodSuite(), fixture{caseName: "wrong_expectation", sku: "SKU-102", expectedStatus: 201})
}

// targetFunction is the target: it validates the order and writes it. The
// required parameters are the contract.
func targetFunction(label string) ekodb.UserFunction {
	return ekodb.UserFunction{
		Label: label,
		Name:  "Order intake",
		Parameters: map[string]ekodb.ParameterDefinition{
			"sku":      {Required: true},
			"quantity": {Required: true},
		},
		Functions: []ekodb.FunctionStageConfig{
			ekodb.StageInsert(ordersCollection, map[string]interface{}{
				"sku":    "{{sku}}",
				"status": "accepted",
			}, false, nil),
			ekodb.StageReturn(map[string]interface{}{
				"sku":      "{{sku}}",
				"quantity": "{{quantity}}",
				"status":   "accepted",
			}, 201),
		},
	}
}

// testFunction is the coupled test function: it runs the target with the
// fixture's inputs. It shares the target's required parameters, so an input the
// target refuses is refused here too, and the harness sees the same status.
func testFunction(label, target string) ekodb.UserFunction {
	return ekodb.UserFunction{
		Label: label,
		Name:  "Test: order intake against fixtures",
		Parameters: map[string]ekodb.ParameterDefinition{
			"sku":      {Required: true},
			"quantity": {Required: true},
		},
		Functions: []ekodb.FunctionStageConfig{
			ekodb.StageCallFunction(target, map[string]any{
				"sku":      "{{sku}}",
				"quantity": "{{quantity}}",
			}),
			ekodb.StageReturn(map[string]interface{}{"checked": true}, 201),
		},
	}
}

// observedStatus is the HTTP status the caller saw for a failed call. A failure
// that carries no SDK status is recorded as 500.
func observedStatus(err error) int {
	var httpErr *ekodb.HTTPError
	if errors.As(err, &httpErr) {
		return httpErr.StatusCode
	}
	return 500
}

func intPtr(n int) *int {
	return &n
}

type suiteVerdict struct {
	status string
	failed []string
}

// harness carries what every suite run needs.
type harness struct {
	client   *ekodb.Client
	target   string
	testFn   string
	fixtures string
}

// runSuite runs every fixture through the coupled test function, logs each
// result, and promotes the target only when every case matches its expected status.
func (h harness) runSuite(fixtures []fixture) (suiteVerdict, error) {
	// Mock fixture collection: the suite's inputs are stored, so a failing run can be inspected.
	for _, f := range fixtures {
		record := ekodb.Record{
			"case_name":       f.caseName,
			"sku":             f.sku,
			"expected_status": f.expectedStatus,
		}
		if f.quantity != nil {
			record["quantity"] = *f.quantity
		}
		if _, err := h.client.Insert(h.fixtures, record); err != nil {
			return suiteVerdict{}, err
		}
	}

	var failed []string
	for _, f := range fixtures {
		// An absent quantity is left out of the call, not sent as null: the target
		// refuses a missing required parameter, and a null is not the same input.
		params := map[string]interface{}{"sku": f.sku}
		if f.quantity != nil {
			params["quantity"] = *f.quantity
		}
		observed := 201
		if _, err := h.client.CallFunction(h.testFn, params); err != nil {
			observed = observedStatus(err)
		}
		passed := observed == f.expectedStatus
		if _, err := h.client.Insert(testLogsCollection, ekodb.Record{
			"run_id":          runID,
			"case_name":       f.caseName,
			"function_label":  h.target,
			"expected_status": f.expectedStatus,
			"observed_status": observed,
			"passed":          passed,
		}); err != nil {
			return suiteVerdict{}, err
		}
		verdict := "pass"
		if !passed {
			verdict = "FAIL"
		}
		fmt.Printf("  %s %s: expected %d, observed %d\n", verdict, f.caseName, f.expectedStatus, observed)
		if !passed {
			failed = append(failed, f.caseName)
		}
	}

	status := "promoted"
	if len(failed) > 0 {
		status = "blocked"
	}
	if _, err := h.client.Insert(registryCollection, ekodb.Record{
		"function_label": h.target,
		"status":         status,
		"run_id":         runID,
		"failed_cases":   len(failed),
	}); err != nil {
		return suiteVerdict{}, err
	}
	return suiteVerdict{status: status, failed: failed}, nil
}

func run() (runErr error) {
	fmt.Print("=== Self-healing Functions Blueprint (Go) ===\n\n")

	if err := godotenv.Load(); err != nil {
		fmt.Println("No .env file found, using defaults")
	}
	client, err := ekodb.NewClient(getenv("API_BASE_URL", defaultBaseURL), getenv("API_BASE_KEY", defaultAPIKey))
	if err != nil {
		return err
	}

	target := "blueprint_tdd_order_intake_go_" + runID
	testFn := "test_" + target
	fixtures := "test_" + target + "_fixtures"
	labels := []string{testFn, target}
	collections := []string{fixtures, ordersCollection, testLogsCollection, registryCollection}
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

	fmt.Println("--- 1. Collections ---")
	ordersSchema := ekodb.NewSchemaBuilder().
		AddField("sku", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("status", ekodb.NewFieldTypeSchemaBuilder("String").Required().
			Enums([]interface{}{"accepted"}).Build()).
		Build()
	fixturesSchema := ekodb.NewSchemaBuilder().
		AddField("case_name", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("sku", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("quantity", ekodb.NewFieldTypeSchemaBuilder("Integer").Build()).
		AddField("expected_status", ekodb.NewFieldTypeSchemaBuilder("Integer").Required().Build()).
		Build()
	logSchema := ekodb.NewSchemaBuilder().
		AddField("run_id", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("case_name", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("function_label", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("expected_status", ekodb.NewFieldTypeSchemaBuilder("Integer").Required().Build()).
		AddField("observed_status", ekodb.NewFieldTypeSchemaBuilder("Integer").Required().Build()).
		AddField("passed", ekodb.NewFieldTypeSchemaBuilder("Boolean").Required().Build()).
		Build()
	registrySchema := ekodb.NewSchemaBuilder().
		AddField("function_label", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("status", ekodb.NewFieldTypeSchemaBuilder("String").Required().
			Enums([]interface{}{"promoted", "blocked"}).Build()).
		AddField("run_id", ekodb.NewFieldTypeSchemaBuilder("String").Required().Build()).
		AddField("failed_cases", ekodb.NewFieldTypeSchemaBuilder("Integer").Required().Build()).
		Build()
	if err := client.CreateCollection(ordersCollection, ordersSchema); err != nil {
		return err
	}
	if err := client.CreateCollection(fixtures, fixturesSchema); err != nil {
		return err
	}
	if err := client.CreateCollection(testLogsCollection, logSchema); err != nil {
		return err
	}
	if err := client.CreateCollection(registryCollection, registrySchema); err != nil {
		return err
	}
	fmt.Println()

	fmt.Println("--- 2. Target and coupled test function ---")
	if _, err := client.SaveUserFunction(targetFunction(target)); err != nil {
		return err
	}
	if _, err := client.SaveUserFunction(testFunction(testFn, target)); err != nil {
		return err
	}
	fmt.Printf("Saved %s and %s.\n\n", target, testFn)

	h := harness{client: client, target: target, testFn: testFn, fixtures: fixtures}

	fmt.Println("--- 3. Suite with a wrong expectation must block promotion ---")
	blocked, err := h.runSuite(badSuite())
	if err != nil {
		return err
	}
	fmt.Printf("Verdict: %s (failed: %s)\n", blocked.status, strings.Join(blocked.failed, ", "))
	if blocked.status != "blocked" || len(blocked.failed) != 1 {
		return errors.New("the gate did not block the function on the wrong expectation")
	}
	fmt.Println()

	fmt.Println("--- 4. Correct suite promotes the function ---")
	promoted, err := h.runSuite(goodSuite())
	if err != nil {
		return err
	}
	fmt.Printf("Verdict: %s\n", promoted.status)
	if promoted.status != "promoted" {
		return fmt.Errorf("expected promotion, got: %s", strings.Join(promoted.failed, ", "))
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

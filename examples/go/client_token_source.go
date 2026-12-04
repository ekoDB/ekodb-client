// Token source — authenticate with tokens from a function of your own instead
// of an API key.
//
// The client never holds the key and never requests /api/auth/token itself: it
// calls the function when it is created, when the cached token is about to
// expire, and once after a 401.
//
// In production the token comes from a service that keeps the API key. Here the
// example plays that service, by exchanging the key itself.

package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"log"
	"net/http"
	"os"
	"time"

	ekodb "github.com/ekoDB/ekodb-client-go"
	"github.com/joho/godotenv"
)

// issueToken stands in for the service that issues tokens: it exchanges the
// API key.
func issueToken(baseURL, apiKey string) (string, error) {
	body, err := json.Marshal(map[string]string{"api_key": apiKey})
	if err != nil {
		return "", err
	}
	issuer := &http.Client{Timeout: 10 * time.Second}
	resp, err := issuer.Post(baseURL+"/api/auth/token", "application/json", bytes.NewReader(body))
	if err != nil {
		return "", err
	}
	defer func() { _ = resp.Body.Close() }()
	if resp.StatusCode != http.StatusOK {
		return "", fmt.Errorf("token issue failed (%d)", resp.StatusCode)
	}
	var issued struct {
		Token string `json:"token"`
	}
	if err := json.NewDecoder(resp.Body).Decode(&issued); err != nil {
		return "", err
	}
	return issued.Token, nil
}

func run() error {
	if err := godotenv.Load(); err != nil {
		log.Printf("Warning: .env file not found")
	}
	baseURL := os.Getenv("API_BASE_URL")
	if baseURL == "" {
		baseURL = "http://localhost:8080"
	}
	apiKey := os.Getenv("API_BASE_KEY")
	if apiKey == "" {
		apiKey = "a-test-api-key-from-ekodb-0123456789"
	}

	fmt.Print("=== Token Source Example ===\n\n")

	// No APIKey: the client asks the source for every token it needs.
	client, err := ekodb.NewClientWithConfig(ekodb.ClientConfig{
		BaseURL:     baseURL,
		TokenSource: func() (string, error) { return issueToken(baseURL, apiKey) },
		ShouldRetry: true,
	})
	if err != nil {
		return fmt.Errorf("create client: %w", err)
	}

	collections, err := client.ListCollections()
	if err != nil {
		return fmt.Errorf("list collections: %w", err)
	}
	fmt.Printf("✓ Listed %d collections with a token from the source\n", len(collections))

	// The source is asked again once the cache is cleared.
	client.ClearTokenCache()
	if _, err := client.ListCollections(); err != nil {
		return fmt.Errorf("list collections: %w", err)
	}
	fmt.Println("✓ Asked the source for a new token after clearing the cache")

	fmt.Println("\n✓ Token source example complete")
	return nil
}

func main() {
	if err := run(); err != nil {
		log.Fatal(err)
	}
}

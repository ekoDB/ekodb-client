# ekoDB Kotlin Client - Quick Start Guide

Get started with ekoDB Kotlin client in 5 minutes!

## Installation

### Gradle (Kotlin DSL)

```kts
dependencies {
    implementation("io.ekodb:ekodb-client-kt:0.43.0")
}
```

### Gradle (Groovy)

```groovy
dependencies {
    implementation 'io.ekodb:ekodb-client-kt:0.43.0'
}
```

### Maven

```xml
<dependency>
    <groupId>io.ekodb</groupId>
    <artifactId>ekodb-client-kt</artifactId>
    <version>0.43.0</version>
</dependency>
```

## Basic Usage

### 1. Create a Client

```kotlin
import io.ekodb.client.EkoDBClient

suspend fun main() {
    // Create client
    val client = EkoDBClient.builder()
        .baseUrl("http://localhost:8080")
        .apiKey("your-api-key")
        .build()

    // Use the client
    // ... your code here

    // Close when done
    client.close()
}
```

### 2. Insert Documents

```kotlin
import io.ekodb.client.types.Record

// Insert a single document
val user = Record.new()
    .insert("name", "Alice")
    .insert("email", "alice@example.com")
    .insert("age", 30)

val inserted = client.insert("users", user)
println("Inserted: ${inserted["id"]}")
```

For a schema field of type `Vector`, use
`record.insert("embedding", FieldType.vector(listOf(1.0, 0.0, 0.0)))` with
`import io.ekodb.client.types.FieldType`. The unreleased serializer preserves
the Vector tag; `ArrayValue` remains an ordinary array. See
[inserting Vector fields](README.md#inserting-vector-fields) for schema setup.
Search query vectors still take a plain `List<Double>`.

### 3. Query Documents

```kotlin
import io.ekodb.client.QueryBuilder

// Find all documents
val allUsers = client.findAll("users")

// Query with filters
val adultsQuery = QueryBuilder.new()
    .gte("age", 18)
    .limit(10)
    .build()
val adults = client.find("users", adultsQuery)

// Find by ID
val user = client.findById("users", "user-id-123")
```

### 4. Update Documents

```kotlin
// Update a document
val updates = Record.new().insert("age", 31)
client.update("users", "user-id-123", updates)

// Batch update: each entry is a record ID and the fields to change
val batchUpdates = listOf(
    "user-1" to Record.new().insert("status", "active"),
    "user-2" to Record.new().insert("status", "active"),
)
client.batchUpdate("users", batchUpdates)
```

### 5. Delete Documents

```kotlin
import io.ekodb.client.getRecordId

// Delete by ID
client.delete("users", "user-id-123")

// Delete what a query matches: find the records, then delete them by ID
val inactive = client.find("users", QueryBuilder.new().eq("status", "inactive").build())
client.batchDelete("users", inactive.mapNotNull { getRecordId(it) })
```

## Advanced Features

### Query Builder

```kotlin
// Complex queries with fluent API
val query = QueryBuilder.new()
    .eq("status", "active")
    .gte("age", 18)
    .contains("email", "@example.com")
    .sortAsc("name")
    .limit(20)
    .skip(0)
    .build()

val results = client.find("users", query)
```

### Joins

```kotlin
// Join with another collection
val joinQuery = QueryBuilder.new()
    .joinWith(
        collection = "orders",
        localField = "id",
        foreignField = "user_id",
        alias = "orders",
    )
    .build()

val usersWithOrders = client.find("users", joinQuery)
```

### Typed Search

See the [search guide](README.md#typed-text-vector-and-hybrid-search) for vector
search, metadata prefilters, custom hybrid weights, and the raw JSON escape
hatch. For HNSW, set `efSearch` on `SearchQueryBuilder` to override the index's
`efSearch` default for one request; omit both to use the server default.

```kotlin
import io.ekodb.client.types.SearchQuery

val results = client.search("users", SearchQuery("alice engineer"))
val searchResults = client.search("users", "alice") {
    limit(10)
    fields(listOf("name", "bio"))
    fuzzy(true)
}
println("Found ${searchResults.total} results")
searchResults.results.forEach { println("${it.record}: ${it.score}") }
```

### WebSocket Real-Time Subscriptions

```kotlin
import io.ekodb.client.SubscribeOptions

// Subscribe to the changes made to a collection
val ws = client.websocket("ws://localhost:8080")

val changes = ws.subscribe(
    "users",
    SubscribeOptions(filterField = "status", filterValue = "active"),
)
changes.collect { event ->
    when (event.event) {
        "insert" -> println("New users: ${event.records}")
        "update" -> println("Users updated: ${event.records}")
        "delete" -> println("Users deleted: ${event.recordIds}")
    }
}
```

### AI/Chat Integration

```kotlin
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray

// Create a chat session
val session = client.createChatSession(buildJsonObject {
    put("llm_provider", "openai")
    put("system_prompt", "You are a helpful assistant.")
    putJsonArray("collections") {
        add(buildJsonObject {
            put("collection_name", "documents")
            putJsonArray("fields") {}
        })
    }
})
val chatId = session["chat_id"]?.jsonPrimitive?.content ?: error("No chat_id")

// Send a message
val response = client.chatMessage(chatId, buildJsonObject {
    put("message", "What documents do we have?")
})

println("AI: ${response["responses"]}")
```

### Schema Management

```kotlin
import io.ekodb.client.FieldTypeSchemaBuilder
import io.ekodb.client.SchemaBuilder

// Define a schema
val schema = SchemaBuilder()
    .addField("name", FieldTypeSchemaBuilder("String").required())
    .addField("email", FieldTypeSchemaBuilder("String").required())
    .addField("age", FieldTypeSchemaBuilder("Integer").range(min = 0))
    .build()

// Create collection with schema
client.createCollection("users", schema)

// Get schema
val currentSchema = client.getSchema("users")
```

### TTL (Time-To-Live)

```kotlin
// Insert with TTL (expires in 1 hour)
val tempData = Record.new()
    .insert("session", "abc123")
    .insert("data", "temporary")
client.insert("sessions", tempData, ttl = "1h")
```

### Batch Operations

```kotlin
// Batch insert
val users = listOf(
    Record.new().insert("name", "Alice").insert("age", 30),
    Record.new().insert("name", "Bob").insert("age", 25),
    Record.new().insert("name", "Charlie").insert("age", 35),
)
val inserted = client.batchInsert("users", users)
println("${inserted.successful.size} inserted, ${inserted.failed.size} refused")

// Batch delete
val ids = listOf("id1", "id2", "id3")
client.batchDelete("users", ids)
```

## Error Handling

The unreleased client provides structured HTTP errors. See
[error handling](README.md#error-handling) for retry behavior and safe logging.

```kotlin
import io.ekodb.client.EkoDBHttpException

try {
    val user = client.findById("users", "invalid-id")
} catch (e: EkoDBHttpException) {
    when (e.statusCode) {
        404 -> println("User not found")
        401 -> println("Unauthorized")
        else -> println("Request failed with HTTP ${e.statusCode}")
    }
}
```

## Complete Example

```kotlin
import io.ekodb.client.EkoDBClient
import io.ekodb.client.QueryBuilder
import io.ekodb.client.getRecordId
import io.ekodb.client.types.Record
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    // Create client
    val client = EkoDBClient.builder()
        .baseUrl("http://localhost:8080")
        .apiKey("your-api-key")
        .build()

    try {
        // Insert a user
        val user = Record.new()
            .insert("name", "Alice Johnson")
            .insert("email", "alice@example.com")
            .insert("age", 30)
            .insert("role", "engineer")

        val inserted = client.insert("users", user)
        val userId = getRecordId(inserted) ?: error("No ID returned")
        println("Created user: $userId")

        // Query users
        val query = QueryBuilder.new()
            .eq("role", "engineer")
            .gte("age", 25)
            .sortAsc("name")
            .build()
        val engineers = client.find("users", query)

        println("Found ${engineers.size} engineers")

        // Update user
        client.update("users", userId, Record.new().insert("age", 31))
        println("Updated user age")

        // Search
        val results = client.search("users", "alice engineer")
        println("Search found ${results.total} results")

        // Clean up
        client.delete("users", userId)
        println("Deleted user")

    } finally {
        client.close()
    }
}
```

## Next Steps

- [Full API Documentation](README.md)
- [Examples](../examples/kotlin/examples/)
- [Publishing Guide](PUBLISHING.md)
- [ekoDB Documentation](https://docs.ekodb.io)

## Support

- GitHub Issues: https://github.com/ekoDB/ekodb-client/issues
- Documentation: https://github.com/ekoDB/ekodb-client
- Email: support@ekodb.io

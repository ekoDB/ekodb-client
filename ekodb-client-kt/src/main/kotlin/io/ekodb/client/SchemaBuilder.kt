package io.ekodb.client

import kotlinx.serialization.json.*

/**
 * Fluent builder for field type schemas with constraints and indexes.
 * The type name is matched without regard to case and always emitted in the
 * server's exact case (for example, "string" becomes "String"). A name the
 * server does not know throws [IllegalArgumentException] when the builder is
 * created, instead of failing later with a 400 from the server.
 *
 * Example:
 * ```kotlin
 * val field = FieldTypeSchemaBuilder("String")
 *     .required()
 *     .unique()
 *     .textIndex()
 *     .build()
 * ```
 */
class FieldTypeSchemaBuilder(fieldType: String) {
    private val fieldType: String = exactFieldType(fieldType)
    private var required = false
    private var unique = false
    private var default: JsonElement? = null
    private var enums: List<JsonElement>? = null
    private var min: JsonElement? = null
    private var max: JsonElement? = null
    private var regex: String? = null
    private var index: JsonObject? = null

    /** Mark the field as required. */
    fun required() = apply { this.required = true }

    /** Enforce uniqueness on this field. */
    fun unique() = apply { this.unique = true }

    /** Set a default value for the field. */
    fun defaultValue(value: JsonElement) = apply { this.default = value }

    /** Set a default string value. */
    fun defaultValue(value: String) = apply { this.default = JsonPrimitive(value) }

    /** Set a default numeric value. */
    fun defaultValue(value: Number) = apply { this.default = JsonPrimitive(value) }

    /** Set a default boolean value. */
    fun defaultValue(value: Boolean) = apply { this.default = JsonPrimitive(value) }

    /** Restrict field to a set of allowed values. */
    fun enums(values: List<JsonElement>) = apply { this.enums = values }

    /** Restrict field to a set of allowed string values. */
    fun enumStrings(vararg values: String) = apply {
        this.enums = values.map { JsonPrimitive(it) }
    }

    /** Set min/max value constraints. */
    fun range(min: Number? = null, max: Number? = null) = apply {
        min?.let { this.min = JsonPrimitive(it) }
        max?.let { this.max = JsonPrimitive(it) }
    }

    /** Set a regex validation pattern. */
    fun pattern(regex: String) = apply { this.regex = regex }

    /** Add a full-text search index. */
    fun textIndex(language: String = "english", analyzer: String? = null) = apply {
        this.index = buildJsonObject {
            put("type", "text")
            put("language", language)
            analyzer?.let { put("analyzer", it) }
        }
    }

    /**
     * Add a vector similarity search index.
     * Use field type "Vector" or "Array"; the index type itself is "vector".
     *
     * @param algorithm Index algorithm ("flat", "hnsw", "ivf")
     * @param metric Distance metric ("cosine", "euclidean", "dotproduct")
     * @param m HNSW parameter for max connections per node
     * @param efConstruction HNSW parameter for construction-time search width
     * @param efSearch Default HNSW search beam width; request values override it
     * @param dimension Fixed vector length enforced from the first write; the server
     *     refuses a value that is not a positive integer
     */
    fun vectorIndex(
        algorithm: String = "flat",
        metric: String = "cosine",
        m: Int = 16,
        efConstruction: Int = 200,
        efSearch: Int? = null,
        dimension: Int? = null
    ) = apply {
        this.index = buildJsonObject {
            put("type", "vector")
            put("algorithm", algorithm)
            put("metric", metric)
            put("m", m)
            put("ef_construction", efConstruction)
            if (efSearch != null) put("ef_search", efSearch)
            if (dimension != null) put("dimension", dimension)
        }
    }

    /** Add a B-tree index for range queries and exact matches. */
    fun btreeIndex() = apply {
        this.index = buildJsonObject { put("type", "btree") }
    }

    /** Add a hash index for exact matches (faster than B-tree). */
    fun hashIndex() = apply {
        this.index = buildJsonObject { put("type", "hash") }
    }

    /** Build the field type schema as a JsonObject. */
    fun build(): JsonObject = buildJsonObject {
        put("field_type", fieldType)
        put("required", required)
        put("unique", unique)
        default?.let { put("default", it) }
        enums?.let { put("enums", JsonArray(it)) }
        min?.let { put("min", it) }
        max?.let { put("max", it) }
        regex?.let { put("regex", it) }
        index?.let { put("index", it) }
    }

    companion object {
        /**
         * Returns the server's exact-case name for [name], matching without regard to
         * case. Throws [IllegalArgumentException] for a name the server does not know.
         */
        fun exactFieldType(name: String): String =
            canonicalFieldTypes.firstOrNull { it.equals(name, ignoreCase = true) }
                ?: throw IllegalArgumentException(
                    "Unknown field type '$name'; expected one of: ${canonicalFieldTypes.joinToString(", ")}"
                )

        /** Field type names the server accepts for a schema's `field_type`, in exact case. */
        val canonicalFieldTypes: List<String> = listOf(
            "String", "Integer", "Float", "Boolean", "DateTime", "UUID", "Array", "Object",
            "Decimal", "Bytes", "Null", "Number", "Set", "Vector", "Binary", "Duration"
        )
    }
}

/**
 * One field's entry in an [EkoDBClient.updateSchemaConstraints] request. Every
 * attribute is optional and only the ones set are serialized. Current servers
 * replace a named field's constraints rather than merging them: each update
 * must set [unique], [required] and [enums] (an update without one is refused),
 * [max], [min] and [regex] are cleared when left unset, and [default] and
 * [fieldType] change only when set. `enums = emptyList()` clears the field's
 * enums.
 *
 * Example:
 * ```kotlin
 * client.updateSchemaConstraints(
 *     "users",
 *     mapOf("email" to SchemaConstraintUpdate(unique = true, required = true, enums = emptyList()))
 * )
 * ```
 */
data class SchemaConstraintUpdate(
    val fieldType: String? = null,
    val default: JsonElement? = null,
    val unique: Boolean? = null,
    val required: Boolean? = null,
    val enums: List<JsonElement>? = null,
    val max: Double? = null,
    val min: Double? = null,
    val regex: String? = null,
) {
    /**
     * Build this update as a JsonObject, omitting attributes left unset. A set
     * [fieldType] is sent in the server's exact case, which is what the server
     * compares; an unknown name throws [IllegalArgumentException].
     */
    fun toJsonObject(): JsonObject = buildJsonObject {
        fieldType?.let { put("field_type", FieldTypeSchemaBuilder.exactFieldType(it)) }
        default?.let { put("default", it) }
        unique?.let { put("unique", it) }
        required?.let { put("required", it) }
        enums?.let { put("enums", JsonArray(it)) }
        max?.let { put("max", it) }
        min?.let { put("min", it) }
        regex?.let { put("regex", it) }
    }
}

/**
 * Returns [schema] with every field's `field_type` in the server's exact case,
 * which is what the server compares, so a schema written by hand with "string"
 * is sent as "String". An unknown or non-string name throws
 * [IllegalArgumentException] naming the field. A field without a `field_type`,
 * or a schema without `fields`, is passed through unchanged. [schema] itself is
 * not modified.
 */
internal fun withExactFieldTypes(schema: JsonObject): JsonObject {
    val fields = schema["fields"] as? JsonObject ?: return schema
    val exactFields = fields.mapValues { (name, field) ->
        val definition = field as? JsonObject ?: return@mapValues field
        val type = definition["field_type"] ?: return@mapValues field
        val text = (type as? JsonPrimitive)?.takeIf { it.isString }?.content
            ?: throw IllegalArgumentException(
                "Field '$name': Unknown field type $type; expected one of: ${FieldTypeSchemaBuilder.canonicalFieldTypes.joinToString(", ")}"
            )
        val exact = try {
            FieldTypeSchemaBuilder.exactFieldType(text)
        } catch (e: IllegalArgumentException) {
            throw IllegalArgumentException("Field '$name': ${e.message}", e)
        }
        JsonObject(definition + ("field_type" to JsonPrimitive(exact)))
    }
    return JsonObject(schema + ("fields" to JsonObject(exactFields)))
}

/**
 * Fluent builder for collection schemas.
 *
 * Example:
 * ```kotlin
 * val schema = SchemaBuilder()
 *     .addField("name", FieldTypeSchemaBuilder("String").required().build())
 *     .addField("email", FieldTypeSchemaBuilder("String").unique().build())
 *     .build()
 *
 * client.createCollection("users", schema)
 * ```
 */
class SchemaBuilder {
    private val fields = mutableMapOf<String, JsonObject>()
    private var bypassRipple = true
    private var version = 1

    /** Add a field definition from a pre-built JsonObject. */
    fun addField(name: String, fieldSchema: JsonObject) = apply {
        fields[name] = fieldSchema
    }

    /** Add a field definition from a builder (auto-built). */
    fun addField(name: String, builder: FieldTypeSchemaBuilder) = apply {
        fields[name] = builder.build()
    }

    /** Set whether to bypass ripple on collection creation. */
    fun bypassRipple(bypass: Boolean = true) = apply { this.bypassRipple = bypass }

    /** Set the schema version. */
    fun version(version: Int) = apply { this.version = version }

    /** Build the final schema as a JsonObject. */
    fun build(): JsonObject = buildJsonObject {
        put("fields", buildJsonObject {
            fields.forEach { (name, schema) -> put(name, schema) }
        })
        put("version", version)
        put("bypass_ripple", bypassRipple)
    }
}

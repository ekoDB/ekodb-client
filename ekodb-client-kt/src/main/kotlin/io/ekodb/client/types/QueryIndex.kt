package io.ekodb.client.types

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

/** The structure a query index is built on. Sent to the server as `Hash` or `BTree`. */
@Serializable
enum class QueryIndexType {
    Hash,
    BTree,
}

/**
 * A query index to create on a collection.
 *
 * [fields] with one entry is a single-field index; with several it is a composite
 * index over those fields, in order. [unique] refuses a write that repeats an
 * existing combination of values across the collection.
 */
data class QueryIndexRequest(
    /** Name of the index, as it appears in listings. */
    val label: String,
    /** The fields the index covers, in order. */
    val fields: List<String>,
    /** The index structure. */
    val indexType: QueryIndexType = QueryIndexType.Hash,
    /** Whether the combination of values must be unique across the collection. */
    val unique: Boolean = false,
    /** Whether records that lack one of the fields are left out of the index. */
    val sparse: Boolean = false,
)

/** A query index as the server reports it. */
@Serializable
data class QueryIndex(
    /** The index's label. */
    val label: String,
    /** The collection the index is on. */
    val collection: String,
    /** The field, for a single-field index. */
    val field: String? = null,
    /** The fields the index covers, in order. */
    val fields: List<String>,
    /** The index structure. */
    @SerialName("index_type") val indexType: QueryIndexType,
    /** Whether the combination of values is unique across the collection. */
    val unique: Boolean,
    /** Whether records that lack one of the fields are left out of the index. */
    val sparse: Boolean,
)

/** The body of a create response: `{status, message, index}`. */
@Serializable
internal data class QueryIndexCreated(val index: QueryIndex)

/** The body of a list response: `{collection, indexes, count}`. */
@Serializable
internal data class QueryIndexList(val indexes: List<QueryIndex>)

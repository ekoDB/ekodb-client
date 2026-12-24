/**
 * Schema management for collections
 *
 * This module provides types and utilities for defining and managing
 * collection schemas with field types, constraints, and indexes.
 */

/**
 * Vector index algorithm
 */
export enum VectorIndexAlgorithm {
  /** Simple flat index (brute force) */
  Flat = "flat",
  /** Hierarchical Navigable Small World */
  HNSW = "hnsw",
  /** Inverted File Index (for future) */
  IVF = "ivf",
}

/**
 * Distance metric for vector similarity
 */
export enum DistanceMetric {
  Cosine = "cosine",
  Euclidean = "euclidean",
  DotProduct = "dotproduct",
}

/**
 * Index configuration for a field
 */
export type IndexConfig =
  | {
      type: "text";
      language?: string;
      analyzer?: string;
    }
  | {
      type: "vector";
      algorithm?: VectorIndexAlgorithm;
      metric?: DistanceMetric;
      m?: number;
      ef_construction?: number;
      ef_search?: number;
      dimension?: number;
    }
  | {
      type: "btree";
    }
  | {
      type: "hash";
    };

/**
 * The structure a query index is built on. Sent to the server as `"Hash"` or
 * `"BTree"`.
 */
export type QueryIndexType = "Hash" | "BTree";

/**
 * A query index to create on a collection.
 *
 * `fields` with one entry is a single-field index; with several it is a
 * composite index over those fields, in order. `unique` refuses a write that
 * repeats an existing combination of values across the collection.
 */
export interface QueryIndexRequest {
  /** Name of the index, as it appears in listings. */
  label: string;
  /** The fields the index covers, in order. */
  fields: string[];
  /** The index structure. Defaults to `"Hash"` when omitted. */
  index_type?: QueryIndexType;
  /** Whether the combination of values must be unique across the collection. */
  unique?: boolean;
  /** Whether records that lack one of the fields are left out of the index. */
  sparse?: boolean;
}

/**
 * A query index as the server reports it.
 */
export interface QueryIndex {
  /** The index's label. */
  label: string;
  /** The collection the index is on. */
  collection: string;
  /** The field, for a single-field index. */
  field?: string;
  /** The fields the index covers, in order. */
  fields: string[];
  /** The index structure. */
  index_type: QueryIndexType;
  /** Whether the combination of values is unique across the collection. */
  unique: boolean;
  /** Whether records that lack one of the fields are left out of the index. */
  sparse: boolean;
}

/**
 * Field type schema with constraints
 *
 * Valid field types (case-sensitive):
 * - String, Integer, Float, Boolean, DateTime
 * - Array, Object, Vector, Set
 * - UUID, Decimal, Binary, Bytes, Duration, Number, Null
 */
export interface FieldTypeSchema {
  /** Field type - must be one of the valid types (case-sensitive, e.g., "String", "Integer", "Float") */
  field_type: string;
  /** Default value for the field */
  default?: any;
  /** Whether the field must be unique across records */
  unique?: boolean;
  /** Whether the field is required */
  required?: boolean;
  /** Allowed enum values */
  enums?: any[];
  /** Maximum value (for numbers/dates) */
  max?: any;
  /** Minimum value (for numbers/dates) */
  min?: any;
  /** Regex pattern for string validation */
  regex?: string;
  /** Index configuration */
  index?: IndexConfig;
}

/**
 * One field's entry in an `updateSchemaConstraints` request. Every attribute
 * is optional and only the ones set are sent. Current servers replace a named
 * field's constraints rather than merging them: each update must set `unique`,
 * `required` and `enums` (an update without one is refused), `max`, `min` and
 * `regex` are cleared when left unset, and `default` and `field_type` change
 * only when set. `enums: []` clears the field's enums.
 */
export interface SchemaConstraintUpdate {
  /** Field type - must be one of the valid types (case-sensitive, e.g., "String", "Integer", "Float") */
  field_type?: string;
  /** Default value for the field */
  default?: unknown;
  /** Whether the field must be unique across records */
  unique?: boolean;
  /** Whether the field is required */
  required?: boolean;
  /** Allowed enum values */
  enums?: unknown[];
  /** Maximum value (for numbers/dates) */
  max?: number;
  /** Minimum value (for numbers/dates) */
  min?: number;
  /** Regex pattern for string validation */
  regex?: string;
}

/**
 * Collection schema
 */
export interface Schema {
  /** Field definitions */
  fields: Record<string, FieldTypeSchema>;
  /** Schema version */
  version?: number;
  /** Creation timestamp */
  created_at?: string;
  /** Last modification timestamp */
  last_modified?: string;
  /** Whether to bypass ripple replication */
  bypass_ripple?: boolean;
}

/**
 * Collection metadata with analytics
 */
export interface CollectionMetadata {
  /** Schema definition */
  collection: Schema;
  /** Analytics data (if available) */
  analytics?: any;
}

/**
 * Field type names the server accepts for a schema's `field_type`, in exact
 * case.
 */
export const VALID_FIELD_TYPES = [
  "String",
  "Integer",
  "Float",
  "Boolean",
  "DateTime",
  "UUID",
  "Array",
  "Object",
  "Decimal",
  "Bytes",
  "Null",
  "Number",
  "Set",
  "Vector",
  "Binary",
  "Duration",
] as const;

const FIELD_TYPES_BY_LOWER: ReadonlyMap<string, string> = new Map(
  VALID_FIELD_TYPES.map((name) => [name.toLowerCase(), name]),
);

/**
 * Return the exact-case server name for `fieldType`. Matching ignores case, so
 * `"string"` becomes `"String"`. Throws for a name the server does not know,
 * instead of failing later with a 400 from the server.
 */
export function normalizeFieldType(fieldType: string): string {
  const exact =
    typeof fieldType === "string"
      ? FIELD_TYPES_BY_LOWER.get(fieldType.toLowerCase())
      : undefined;
  if (exact === undefined) {
    throw new Error(
      `Unknown field type ${JSON.stringify(fieldType)}; expected one of: ${VALID_FIELD_TYPES.join(", ")}`,
    );
  }
  return exact;
}

/**
 * Builder for constructing field type schemas
 *
 * The field type is matched without regard to case and always emitted in the
 * server's exact case; an unknown name throws when the builder is created.
 *
 * @example
 * ```typescript
 * const field = new FieldTypeSchemaBuilder("String")
 *   .required()
 *   .unique()
 *   .pattern("^[a-z]+$")
 *   .build();
 * ```
 */
export class FieldTypeSchemaBuilder {
  private schema: FieldTypeSchema;

  constructor(fieldType: string) {
    this.schema = { field_type: normalizeFieldType(fieldType) };
  }

  /**
   * Set the field as required
   */
  required(): this {
    this.schema.required = true;
    return this;
  }

  /**
   * Set the field as unique
   */
  unique(): this {
    this.schema.unique = true;
    return this;
  }

  /**
   * Set a default value
   */
  defaultValue(value: any): this {
    this.schema.default = value;
    return this;
  }

  /**
   * Set enum values
   */
  enums(values: any[]): this {
    this.schema.enums = values;
    return this;
  }

  /**
   * Set min/max range
   */
  range(min?: any, max?: any): this {
    this.schema.min = min;
    this.schema.max = max;
    return this;
  }

  /**
   * Set regex pattern
   */
  pattern(regex: string): this {
    this.schema.regex = regex;
    return this;
  }

  /**
   * Add a text index
   */
  textIndex(language: string = "english", analyzer?: string): this {
    this.schema.index = {
      type: "text",
      language,
      analyzer,
    };
    return this;
  }

  /**
   * Add a vector index
   */
  vectorIndex(
    algorithm: VectorIndexAlgorithm = VectorIndexAlgorithm.Flat,
    metric: DistanceMetric = DistanceMetric.Cosine,
    m: number = 16,
    efConstruction: number = 200,
    efSearch?: number,
    dimension?: number,
  ): this {
    this.schema.index = {
      type: "vector",
      algorithm,
      metric,
      m,
      ef_construction: efConstruction,
      ...(efSearch === undefined ? {} : { ef_search: efSearch }),
      ...(dimension === undefined ? {} : { dimension }),
    };
    return this;
  }

  /**
   * Add a B-tree index
   */
  btreeIndex(): this {
    this.schema.index = { type: "btree" };
    return this;
  }

  /**
   * Add a hash index
   */
  hashIndex(): this {
    this.schema.index = { type: "hash" };
    return this;
  }

  /**
   * Build the final FieldTypeSchema
   */
  build(): FieldTypeSchema {
    return this.schema;
  }
}

/**
 * Builder for constructing collection schemas
 *
 * @example
 * ```typescript
 * const schema = new SchemaBuilder()
 *   .addField("name", new FieldTypeSchemaBuilder("String").required())
 *   .addField("email", new FieldTypeSchemaBuilder("String").unique())
 *   .addField("age", new FieldTypeSchemaBuilder("Number").range(0, 150))
 *   .build();
 *
 * await client.createCollection("users", schema);
 * ```
 */
export class SchemaBuilder {
  private schema: Schema;

  constructor() {
    this.schema = {
      fields: {},
      version: 1,
      bypass_ripple: true,
    };
  }

  /**
   * Add a field to the schema
   */
  addField(
    name: string,
    field: FieldTypeSchema | FieldTypeSchemaBuilder,
  ): this {
    this.schema.fields[name] =
      field instanceof FieldTypeSchemaBuilder ? field.build() : field;
    return this;
  }

  /**
   * Set bypass_ripple flag
   */
  bypassRipple(bypass: boolean): this {
    this.schema.bypass_ripple = bypass;
    return this;
  }

  /**
   * Set schema version
   */
  version(version: number): this {
    this.schema.version = version;
    return this;
  }

  /**
   * Build the final Schema
   */
  build(): Schema {
    return this.schema;
  }
}

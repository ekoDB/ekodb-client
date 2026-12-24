export {
  EkoDBClient,
  WebSocketClient,
  EventStream,
  SerializationFormat,
  MergeStrategy,
  RateLimitError,
  EkoDBApiError,
  SchemaCache,
  extractRecordId,
  HealthStatus,
  parseHealthStatus,
  HealthOK,
  HealthDegraded,
  HealthUnknown,
} from "./client";
export type { HealthState, ScheduleStats } from "./client";
export { QueryBuilder, SortOrder } from "./query-builder";
export { queryExpression, assertQueryExpression } from "./query-expression";
export type {
  QueryExpression,
  QueryConditionExpression,
  QueryLogicalExpression,
  QueryConditionOperator,
} from "./query-expression";
export { SearchQueryBuilder } from "./search";
export {
  SchemaBuilder,
  FieldTypeSchemaBuilder,
  VALID_FIELD_TYPES,
  normalizeFieldType,
  VectorIndexAlgorithm,
  DistanceMetric,
} from "./schema";
export { JoinBuilder } from "./join";
export { Stage, ChatMessage, parameterRef } from "./functions";
export type { ParameterRef } from "./functions";
export {
  getValue,
  getValues,
  extractRecord,
  getDateTimeValue,
  getUUIDValue,
  getDecimalValue,
  getDurationValue,
  getBytesValue,
  getBinaryValue,
  getArrayValue,
  getSetValue,
  getVectorValue,
  getObjectValue,
  Field,
} from "./utils";
export type { WrappedFieldValue } from "./utils";
export type { SearchQuery, SearchResult, SearchResponse } from "./search";
export type {
  Schema,
  FieldTypeSchema,
  IndexConfig,
  CollectionMetadata,
  SchemaConstraintUpdate,
  QueryIndex,
  QueryIndexRequest,
  QueryIndexType,
} from "./schema";
export type { JoinConfig } from "./join";
export type {
  UserFunction,
  RunAs,
  Principal,
  TransactionConfig,
  ParameterDefinition,
  FunctionStageConfig,
  FunctionCondition,
  JwtAlgorithm,
  GroupFunctionConfig,
  SortFieldConfig,
  FunctionResult,
  FunctionStats,
  StageStats,
} from "./functions";
export type {
  MutationNotification,
  ChatStreamEvent,
  ClientToolDefinition,
  ChatSendOptions,
  SubscribeOptions,
} from "./client";
export type {
  Record,
  Query,
  BatchOperationResult,
  ClientConfig,
  TokenSource,
  RateLimitInfo,
  CollectionConfig,
  ChatRequest,
  CreateChatSessionRequest,
  ChatMessageRequest,
  TokenUsage,
  ChatResponse,
  ChatSession,
  ChatSessionResponse,
  ListSessionsQuery,
  ListSessionsResponse,
  GetMessagesQuery,
  GetMessagesResponse,
  UpdateSessionRequest,
  MergeSessionsRequest,
  ChatModels,
  ChatProviderState,
  ChatProviderStatus,
  CompactChatRequest,
  CompactChatResponse,
  EmbedRequest,
  EmbedResponse,
  RawCompletionRequest,
  RawCompletionResponse,
  ToolChoice,
  ToolConfig,
} from "./client";

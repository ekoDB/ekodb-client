import { describe, expect, it } from "vitest";
import {
  FieldTypeSchemaBuilder,
  SchemaBuilder,
  VALID_FIELD_TYPES,
  normalizeFieldType,
} from "./schema";

// The server validates a schema's field_type in exact case, so the builder must
// emit the exact name for any casing of a valid type and refuse anything else
// before a request is made.
describe("field type names", () => {
  it("lists the sixteen names the server accepts", () => {
    expect([...VALID_FIELD_TYPES]).toEqual([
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
    ]);
  });

  it.each(VALID_FIELD_TYPES.map((name) => [name]))(
    "emits %s in exact case for exact, lower and upper case input",
    (name) => {
      for (const input of [name, name.toLowerCase(), name.toUpperCase()]) {
        expect(new FieldTypeSchemaBuilder(input).build().field_type).toBe(name);
        expect(normalizeFieldType(input)).toBe(name);
      }
    },
  );

  it("emits the exact-case name inside a built schema", () => {
    const schema = new SchemaBuilder()
      .addField("name", new FieldTypeSchemaBuilder("string").required())
      .addField("age", new FieldTypeSchemaBuilder("number"))
      .build();
    expect(schema.fields.name.field_type).toBe("String");
    expect(schema.fields.age.field_type).toBe("Number");
  });

  it.each(["", "str", "Strings", "Text", " String", "string "])(
    "rejects the unknown name %j when the builder is created",
    (name) => {
      expect(() => new FieldTypeSchemaBuilder(name)).toThrow(
        /Unknown field type/,
      );
    },
  );

  it("rejects a non-string name", () => {
    expect(() => new FieldTypeSchemaBuilder(undefined as never)).toThrow(
      /Unknown field type/,
    );
  });
});

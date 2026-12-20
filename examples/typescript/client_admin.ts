/**
 * Read-only by default; EKODB_ADMIN_LIVE=1 creates and revokes one disposable key.
 * With EKODB_BOOTSTRAP_ADMIN_KEY also set, the live run adds the bootstrap registration
 * step below.
 */
import {
  EkoDBAdminClient,
  registerBootstrapApiKey,
} from "@ekodb/ekodb-client/admin";
import { randomUUID } from "node:crypto";
import * as dotenv from "dotenv";
dotenv.config();

/**
 * Bootstrap registration (live run only, with EKODB_BOOTSTRAP_ADMIN_KEY set). That key
 * is the bootstrap admin key; it is only sent in the registration body, never
 * printed. The step registers one disposable non-admin key with it, then the
 * owner client revokes that key and checks it is gone.
 */
async function bootstrapRegistration(
  baseURL: string,
  ownerKey: string,
  owner: EkoDBAdminClient,
  ownerIsAdmin: boolean,
) {
  const bootstrapKey = process.env.EKODB_BOOTSTRAP_ADMIN_KEY!;
  if (!bootstrapKey) throw new Error("EKODB_BOOTSTRAP_ADMIN_KEY is required");
  if (!ownerIsAdmin)
    throw new Error("An owner admin key is required to revoke the key");
  const label = `sdk-ts-bootstrap-example-${randomUUID()}`;
  console.log(`Bootstrap disposable cleanup label: ${label}`);
  const created = await registerBootstrapApiKey(
    { baseURL, apiKey: bootstrapKey },
    { label },
  );
  try {
    if (
      created.is_admin ||
      created.key === bootstrapKey ||
      created.key === ownerKey
    )
      throw new Error("Unexpected bootstrap registration");
    console.log("Bootstrap registration returned a non-admin key");
  } finally {
    // Revoke only the key this step registered: never the owner's or the bootstrap key.
    if (created.key !== bootstrapKey && created.key !== ownerKey) {
      await owner.revokeApiKey(created.key);
      if ((await owner.listApiKeys()).some((key) => key.label === label))
        throw new Error(`Bootstrap cleanup failed for label ${label}`);
    }
  }
  console.log("Bootstrap registration verified; disposable key revoked");
}

async function main() {
  const baseURL = process.env.API_BASE_URL!;
  const owner = process.env.API_BASE_KEY!;
  if (!baseURL || !owner)
    throw new Error("API_BASE_URL and API_BASE_KEY are required");
  const admin = new EkoDBAdminClient({ baseURL, apiKey: owner });
  const current = await admin.getPermissions();
  console.log("Admin permissions read successfully");
  if (process.env.EKODB_ADMIN_LIVE !== "1") return;
  if (!current.is_admin) throw new Error("An admin key is required");
  if (process.env.EKODB_BOOTSTRAP_ADMIN_KEY)
    await bootstrapRegistration(baseURL, owner, admin, current.is_admin);
  const label = `sdk-ts-admin-example-${randomUUID()}`;
  console.log(`Disposable cleanup label: ${label}`);
  try {
    const created = await admin.createApiKey({
      label,
      collection_permissions: { sdk_admin_probe: ["read"] },
      function_permissions: { [`${label}-registered`]: ["call"] },
    });
    if (created.key === owner || created.is_admin)
      throw new Error("Unexpected disposable key");
    const scoped = new EkoDBAdminClient({ baseURL, apiKey: created.key });
    if ((await scoped.getPermissions()).is_admin)
      throw new Error("Unexpected admin grant");
    const modern = await admin.usesKeyPermissionRoutes();
    if (modern) {
      if (
        !created.id ||
        !(await admin.listApiKeys()).some(
          (key) => key.id === created.id && key.label === label,
        )
      )
        throw new Error("Registration/listing omitted key id");
      const prefix = `sdk-admin:${label}:`;
      const change = await admin.putApiKeyKvPermissions({
        key_id: created.id,
        prefix,
        read: true,
        write: false,
      });
      if (!change.after?.read || change.after.write)
        throw new Error("KV grant creation failed");
      await admin.patchApiKeyKvPermissions({
        key_id: created.id,
        prefix,
        write: true,
      });
      if (
        (await admin.deleteApiKeyKvPermissions(created.id, prefix)).after !==
        null
      )
        throw new Error("KV grant removal failed");
      // Stored-function call grants (needs a server that supports them).
      const held = await admin.listApiKeyFunctionPermissions(created.id);
      if (!held.some((grant) => grant.pattern === `${label}-registered`))
        throw new Error("Registered function grant missing");
      const functionPattern = `${label}-*`;
      const granted = await admin.putApiKeyFunctionPermissions(
        created.id,
        functionPattern,
      );
      if (granted.before !== null || granted.after?.pattern !== functionPattern)
        throw new Error("Function grant creation failed");
      if (
        (await admin.getApiKeyFunctionPermissions(created.id, functionPattern))
          .pattern !== functionPattern
      )
        throw new Error("Function grant readback failed");
      if (
        (
          await admin.deleteApiKeyFunctionPermissions(
            created.id,
            functionPattern,
          )
        ).after !== null
      )
        throw new Error("Function grant removal failed");
    }
    const edit = async (
      body: {
        collection: string;
        read: boolean;
        write: boolean;
        select_fields?: string[] | null;
        exclude_fields?: string[] | null;
        writable_fields?: string[] | null;
      },
      replace = false,
    ) => {
      if (modern) {
        const request = { ...body, key_id: created.id! };
        return replace
          ? admin.putApiKeyCollectionPermissions(request)
          : admin.updateApiKeyCollectionPermissions(request);
      }
      return admin.legacyUpdateApiKeyCollectionPermissions({
        ...body,
        api_key: created.key,
      });
    };
    await edit(
      {
        collection: "sdk_admin_probe",
        read: true,
        write: true,
        select_fields: ["public"],
        exclude_fields: ["secret"],
        writable_fields: ["public"],
      },
      true,
    );
    const initial = (
      await new EkoDBAdminClient({
        baseURL,
        apiKey: created.key,
      }).getPermissions()
    ).collection_permissions.sdk_admin_probe;
    if (
      !initial?.read ||
      !initial.write ||
      JSON.stringify(initial.select_fields) !== '["public"]' ||
      JSON.stringify(initial.exclude_fields) !== '["secret"]' ||
      JSON.stringify(initial.writable_fields) !== '["public"]'
    )
      throw new Error("Initial restriction readback failed");
    await edit({
      collection: "sdk_admin_probe",
      read: true,
      write: false,
      exclude_fields: null,
      writable_fields: [],
    });
    const grant = (
      await new EkoDBAdminClient({
        baseURL,
        apiKey: created.key,
      }).getPermissions()
    ).collection_permissions.sdk_admin_probe;
    if (
      !grant?.read ||
      grant.write ||
      JSON.stringify(grant.select_fields) !== '["public"]' ||
      grant.exclude_fields !== null ||
      JSON.stringify(grant.writable_fields) !== "[]"
    )
      throw new Error("Restriction readback failed");
  } finally {
    const matches = (await admin.listApiKeys()).filter(
      (key) => key.label === label,
    );
    if (matches.length > 1 || matches.some((key) => key.key === owner))
      throw new Error("Unexpected disposable cleanup match");
    for (const key of matches) await admin.revokeApiKey(key.id ?? key.key);
    if ((await admin.listApiKeys()).some((key) => key.label === label))
      throw new Error(`Disposable cleanup failed for label ${label}`);
  }
  console.log("Disposable admin lifecycle verified; no matching key remains");
}
main().catch(() => {
  console.error(
    "Admin example failed; use the disposable cleanup label printed above if needed",
  );
  process.exitCode = 1;
});

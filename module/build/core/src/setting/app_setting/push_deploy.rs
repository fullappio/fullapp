//! Automatic push notification backend provisioning and deployment for Firebase, Firebase FCM Only,
//! Supabase, Appwrite, and OneSignal. Uses Mobile Deployment App Store credentials (Team ID, APNs Key ID,
//! `.p8` private key, Bundle ID) and active backend admin connections to configure everything in one click.

use crate::core::model::Project;
use crate::core::project_setting as setting;
use crate::setting::app_setting::{mobile_deployment, push};
use crate::setting::integration::admin::{self, Conn, FunctionSpec};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PushDeployStep {
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct PushDeployReport {
    pub backend: String,
    pub deployed: bool,
    pub steps: Vec<PushDeployStep>,
    pub warnings: Vec<String>,
}

/// Idempotent PostgreSQL migration for Supabase push notifications (`push_tokens` + `push_notifications` + RLS).
pub const SUPABASE_PUSH_SQL: &str = r#"create table if not exists public.push_tokens (
  id uuid primary key default gen_random_uuid(),
  user_id uuid references auth.users(id) on delete cascade,
  token text not null unique,
  platform text not null default 'unknown',
  topics text[] not null default '{}',
  updated_at timestamptz not null default now()
);
create index if not exists push_tokens_user_idx on public.push_tokens(user_id);
create index if not exists push_tokens_topics_idx on public.push_tokens using gin(topics);

create table if not exists public.push_notifications (
  id uuid primary key default gen_random_uuid(),
  title text not null,
  body text not null,
  image_url text,
  page text,
  target_users uuid[],
  topic text,
  scheduled_at timestamptz,
  status text not null default 'pending',
  sent_count integer not null default 0,
  created_by uuid references auth.users(id) on delete set null,
  created_at timestamptz not null default now()
);

alter table public.push_tokens enable row level security;
alter table public.push_notifications enable row level security;

do $$ begin
  if not exists (select 1 from pg_policies where schemaname = 'public' and tablename = 'push_tokens' and policyname = 'push_tokens_self_all') then
    create policy push_tokens_self_all on public.push_tokens for all using (auth.uid() = user_id) with check (auth.uid() = user_id);
  end if;
  if not exists (select 1 from pg_policies where schemaname = 'public' and tablename = 'push_notifications' and policyname = 'push_notifications_auth_insert') then
    create policy push_notifications_auth_insert on public.push_notifications for insert with check (auth.role() = 'authenticated');
  end if;
  if not exists (select 1 from pg_policies where schemaname = 'public' and tablename = 'push_notifications' and policyname = 'push_notifications_own_manage') then
    create policy push_notifications_own_manage on public.push_notifications for all using (auth.uid() = created_by);
  end if;
end $$;
"#;

/// Deno Edge Function deployed automatically to Supabase (`send-push-notification`).
/// Sends via Firebase Cloud Messaging HTTP v1 and/or Apple APNs (ES256 JWT) using the synced secrets.
pub const SUPABASE_PUSH_EDGE_FN: &str = r#"import { createClient } from "https://esm.sh/@supabase/supabase-js@2";

const SUPABASE_URL = Deno.env.get("SUPABASE_URL") ?? "";
const SERVICE_ROLE_KEY = Deno.env.get("SUPABASE_SERVICE_ROLE_KEY") ?? "";
const FCM_SERVER_KEY = Deno.env.get("FCM_SERVER_KEY") ?? "";
const APNS_KEY_ID = Deno.env.get("APNS_KEY_ID") ?? "";
const APNS_TEAM_ID = Deno.env.get("APNS_TEAM_ID") ?? "";
const APNS_BUNDLE_ID = Deno.env.get("APNS_BUNDLE_ID") ?? "";
const APNS_PRIVATE_KEY = Deno.env.get("APNS_PRIVATE_KEY") ?? "";
const APNS_SANDBOX = (Deno.env.get("APNS_SANDBOX") ?? "false") === "true";

function b64url(data: Uint8Array | string): string {
  const bytes = typeof data === "string" ? new TextEncoder().encode(data) : data;
  let bin = "";
  for (const b of bytes) bin += String.fromCharCode(b);
  return btoa(bin).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

async function apnsJwt(): Promise<string | null> {
  if (!APNS_KEY_ID || !APNS_TEAM_ID || !APNS_PRIVATE_KEY) return null;
  const pem = APNS_PRIVATE_KEY.replace(/-----[^-]+-----/g, "").replace(/\s+/g, "");
  const raw = Uint8Array.from(atob(pem), (c) => c.charCodeAt(0));
  const key = await crypto.subtle.importKey("pkcs8", raw, { name: "ECDSA", namedCurve: "P-256" }, false, ["sign"]);
  const header = b64url(JSON.stringify({ alg: "ES256", kid: APNS_KEY_ID }));
  const payload = b64url(JSON.stringify({ iss: APNS_TEAM_ID, iat: Math.floor(Date.now() / 1000) }));
  const sig = new Uint8Array(await crypto.subtle.sign({ name: "ECDSA", hash: "SHA-256" }, key, new TextEncoder().encode(`${header}.${payload}`)));
  return `${header}.${payload}.${b64url(sig)}`;
}

Deno.serve(async (req) => {
  if (req.method !== "POST") return new Response("Method not allowed", { status: 405 });
  const body = await req.json();
  const title = String(body.title ?? "");
  const message = String(body.body ?? body.message ?? "");
  const imageUrl = body.image_url ? String(body.image_url) : undefined;
  const page = body.page ? String(body.page) : "";
  const topic = body.topic ? String(body.topic) : undefined;
  const users: string[] = Array.isArray(body.users) ? body.users.map(String) : [];
  const directTarget = body.target ? String(body.target) : "";
  const scheduledAt = body.scheduled_time ? String(body.scheduled_time) : null;

  const supabase = createClient(SUPABASE_URL, SERVICE_ROLE_KEY);
  const { data: logRow } = await supabase
    .from("push_notifications")
    .insert({ title, body: message, image_url: imageUrl, page, target_users: users.length ? users : null, topic, scheduled_at: scheduledAt, status: scheduledAt ? "scheduled" : "sending" })
    .select("id")
    .single();

  if (scheduledAt && new Date(scheduledAt).getTime() > Date.now()) {
    return Response.json({ ok: true, id: logRow?.id ?? "scheduled", status: "scheduled" });
  }

  let tokens: { token: string; platform: string }[] = [];
  if (directTarget) {
    tokens = [{ token: directTarget, platform: "ios" }];
  } else {
    let q = supabase.from("push_tokens").select("token, platform");
    if (users.length > 0) q = q.in("user_id", users);
    if (topic) q = q.contains("topics", [topic]);
    const { data } = await q;
    tokens = (data ?? []) as { token: string; platform: string }[];
  }

  const jwt = await apnsJwt();
  const apnsHost = APNS_SANDBOX ? "https://api.sandbox.push.apple.com" : "https://api.push.apple.com";
  let sent = 0;

  for (const t of tokens) {
    if (jwt && APNS_BUNDLE_ID && t.platform === "ios" && !t.token.includes(":")) {
      const res = await fetch(`${apnsHost}/3/device/${t.token}`, {
        method: "POST",
        headers: { authorization: `bearer ${jwt}`, "apns-topic": APNS_BUNDLE_ID, "apns-push-type": "alert" },
        body: JSON.stringify({ aps: { alert: { title, body: message }, sound: "default" }, page, image_url: imageUrl }),
      });
      if (res.ok) sent++;
    } else if (FCM_SERVER_KEY) {
      const res = await fetch("https://fcm.googleapis.com/fcm/send", {
        method: "POST",
        headers: { authorization: `key=${FCM_SERVER_KEY}`, "content-type": "application/json" },
        body: JSON.stringify({ to: t.token, notification: { title, body: message, image: imageUrl }, data: { page } }),
      });
      if (res.ok) sent++;
    }
  }

  if (logRow?.id) {
    await supabase.from("push_notifications").update({ status: "succeeded", sent_count: sent }).eq("id", logRow.id);
  }
  return Response.json({ ok: true, id: logRow?.id ?? "sent", sent });
});
"#;

/// Node.js Appwrite Function deployed automatically (`send-push-notification`) using Appwrite Messaging.
pub const APPWRITE_PUSH_FN: &str = r#"import { Client, Messaging, ID } from "node-appwrite";

export default async ({ req, res }) => {
  const payload = typeof req.body === "string" ? JSON.parse(req.body || "{}") : (req.body || {});
  const client = new Client()
    .setEndpoint(process.env.APPWRITE_FUNCTION_API_ENDPOINT)
    .setProject(process.env.APPWRITE_FUNCTION_PROJECT_ID)
    .setKey(req.headers["x-appwrite-key"] || process.env.APPWRITE_API_KEY || "");
  const messaging = new Messaging(client);
  const title = String(payload.title || "");
  const body = String(payload.body || payload.message || "");
  const topics = payload.topic ? [String(payload.topic)] : [];
  const users = Array.isArray(payload.users) ? payload.users.map(String) : [];
  const targets = Array.isArray(payload.targets) ? payload.targets.map(String) : [];
  const scheduledAt = payload.scheduled_time ? String(payload.scheduled_time) : undefined;
  const msg = await messaging.createPush(
    ID.unique(),
    title,
    body,
    topics,
    users,
    targets,
    { page: String(payload.page || "") },
    undefined,
    payload.image_url ? String(payload.image_url) : undefined,
    undefined,
    undefined,
    undefined,
    undefined,
    undefined,
    undefined,
    scheduledAt
  );
  return res.json({ ok: true, id: msg.$id });
};
"#;

/// Deploys and wires the push notification system automatically for the active push backend
/// (`Firebase`, `Firebase FCM Only`, `Supabase`, `Appwrite`, or `OneSignal`).
/// Runs synchronously (call on a background thread from UI, or directly from MCP / tests).
pub fn deploy_push_backend(
    p: &mut Project,
    conn: Option<&Conn>,
    firebase_service_account_json: Option<&str>,
) -> Result<PushDeployReport, String> {
    if !push::enabled(p) {
        setting::push::ENABLED.set(p, true);
    }
    let backend = push::backend(p).to_string();
    let mut report = PushDeployReport {
        backend: backend.clone(),
        deployed: false,
        steps: vec![],
        warnings: vec![],
    };

    // Always sync App Store / Play environments first so Team ID, APNs key, and Google iOS Client ID are up to date.
    let sync = mobile_deployment::sync_all_environments(p);
    for a in sync.applied {
        report.steps.push(PushDeployStep { name: "App Store Sync".into(), ok: true, detail: a });
    }

    match backend.as_str() {
        "Firebase FCM Only" => {
            if !crate::setting::project_setup::firebase::export::ready(p) {
                return Err(push::ERROR_FCM_ONLY_FIREBASE.into());
            }
            report.steps.push(PushDeployStep {
                name: "Firebase FCM Transport".into(),
                ok: true,
                detail: "Firebase FCM configured standalone (no Firebase Auth or Firestore required).".into(),
            });
            if !mobile_deployment::apns_ready(p) {
                report.warnings.push(push::WARNING_IOS_APP_STORE_APNS.into());
            }
            mark_deployed(p, &backend);
            report.deployed = true;
        }
        "Firebase" => {
            if !crate::setting::project_setup::firebase::export::ready(p) {
                return Err("Connect Firebase in Project Settings › Backend › Firebase first.".into());
            }
            if !crate::action::online::firebase_auth(p) || setting::auth::USERS_COLLECTION.is_blank(p) {
                return Err(push::ERROR_CONFIG.into());
            }
            let users_col = setting::auth::USERS_COLLECTION.str(p).trim().to_string();
            let js = push::functions_js(
                p,
                crate::action::export::firebase_push_functions_js(&users_col),
            );
            if let Some(c) = conn {
                c.create_or_deploy_function(&FunctionSpec {
                    id: "sendPushNotificationsTrigger".into(),
                    name: "sendPushNotificationsTrigger".into(),
                    runtime: "nodejs20".into(),
                    code: js,
                    verify_jwt: false,
                })?;
                report.steps.push(PushDeployStep {
                    name: "Firebase Cloud Function".into(),
                    ok: true,
                    detail: "Deployed sendPushNotificationsTrigger (Cloud Functions).".into(),
                });
            } else {
                return Err(admin::NO_FIREBASE_ACCESS.into());
            }
            if !mobile_deployment::apns_ready(p) {
                report.warnings.push(push::WARNING_IOS_APP_STORE_APNS.into());
            }
            mark_deployed(p, &backend);
            report.deployed = true;
        }
        "Supabase" => {
            if !crate::setting::integration::supabase::page::ready(p) {
                return Err(push::ERROR_SUPABASE_BACKEND.into());
            }
            let c = conn.ok_or_else(|| admin::NO_ADMIN.to_string())?;
            // 1. Create push_tokens & push_notifications tables + RLS
            c.run_sql(SUPABASE_PUSH_SQL)?;
            report.steps.push(PushDeployStep {
                name: "Supabase Push Tables".into(),
                ok: true,
                detail: "Created public.push_tokens and public.push_notifications with RLS.".into(),
            });
            // 2. Sync APNs secrets automatically from Mobile Deployment App Store
            let team = mobile_deployment::team_id(p);
            let key_id = mobile_deployment::apns_key_id(p);
            let bundle = crate::setting::general::app_details::ios_bundle(p);
            if mobile_deployment::team_id_valid(&team) && !key_id.is_empty() {
                c.set_secret("APNS_TEAM_ID", &team)?;
                c.set_secret("APNS_KEY_ID", &key_id)?;
                c.set_secret("APNS_BUNDLE_ID", &bundle)?;
                c.set_secret("APNS_SANDBOX", if mobile_deployment::apns_sandbox(p) { "true" } else { "false" })?;
                if let Some(pem) = mobile_deployment::apns_private_key_pem(p) {
                    c.set_secret("APNS_PRIVATE_KEY", &pem)?;
                    report.steps.push(PushDeployStep {
                        name: "APNs Secrets".into(),
                        ok: true,
                        detail: format!("Synced APNs Team ID ({team}), Key ID ({key_id}), Bundle ID ({bundle}), and .p8 key to Supabase secrets."),
                    });
                } else {
                    report.warnings.push("APNs .p8 file could not be read from disk; upload it in Mobile Deployment App Store.".into());
                }
            } else {
                report.warnings.push(push::WARNING_IOS_APP_STORE_APNS.into());
            }
            // 3. Deploy send-push-notification Edge Function
            c.create_or_deploy_function(&FunctionSpec {
                id: "send-push-notification".into(),
                name: "send-push-notification".into(),
                runtime: "deno".into(),
                code: SUPABASE_PUSH_EDGE_FN.into(),
                verify_jwt: true,
            })?;
            report.steps.push(PushDeployStep {
                name: "Supabase Edge Function".into(),
                ok: true,
                detail: "Deployed Edge Function send-push-notification.".into(),
            });
            setting::supabase::PUSH.set(p, true);
            mark_deployed(p, &backend);
            report.deployed = true;
        }
        "Appwrite" => {
            if !crate::setting::integration::appwrite::active(p) {
                return Err(push::ERROR_APPWRITE_BACKEND.into());
            }
            let c = conn.ok_or_else(|| admin::NO_ADMIN.to_string())?;
            let bundle = crate::setting::general::app_details::ios_bundle(p);
            let team = mobile_deployment::team_id(p);
            let key_id = mobile_deployment::apns_key_id(p);
            let apns_id = setting::push::APPWRITE_APNS_PROVIDER_ID.get(p);
            let fcm_id = setting::push::APPWRITE_FCM_PROVIDER_ID.get(p);

            // 1. Provision Appwrite Messaging APNs provider automatically from App Store credentials
            if mobile_deployment::team_id_valid(&team) && !key_id.is_empty() {
                if let Some(pem) = mobile_deployment::apns_private_key_pem(p) {
                    c.upsert_appwrite_apns_provider(
                        &apns_id,
                        "FullApp APNs",
                        &pem,
                        &key_id,
                        &team,
                        &bundle,
                        mobile_deployment::apns_sandbox(p),
                    )?;
                    report.steps.push(PushDeployStep {
                        name: "Appwrite APNs Provider".into(),
                        ok: true,
                        detail: format!("Configured Appwrite Messaging APNs provider ({apns_id}) for {bundle}."),
                    });
                } else {
                    report.warnings.push("APNs .p8 file could not be read from disk; upload it in Mobile Deployment App Store.".into());
                }
            } else {
                report.warnings.push(push::WARNING_IOS_APP_STORE_APNS.into());
            }

            // 2. Provision Appwrite Messaging FCM provider if Firebase Service Account JSON is available
            if let Some(sa_json) = firebase_service_account_json.filter(|s| !s.trim().is_empty()) {
                c.upsert_appwrite_fcm_provider(&fcm_id, "FullApp FCM", sa_json)?;
                report.steps.push(PushDeployStep {
                    name: "Appwrite FCM Provider".into(),
                    ok: true,
                    detail: format!("Configured Appwrite Messaging FCM provider ({fcm_id})."),
                });
            } else if setting::push::USE_FCM_TRANSPORT.on(p) {
                report.warnings.push("Add a Firebase Service Account JSON in Backend › Firebase › Admin access to auto-provision the Appwrite FCM provider for Android.".into());
            }

            // 3. Deploy Appwrite push trigger function
            c.create_or_deploy_function(&FunctionSpec {
                id: "send-push-notification".into(),
                name: "send-push-notification".into(),
                runtime: "node-22".into(),
                code: APPWRITE_PUSH_FN.into(),
                verify_jwt: false,
            })?;
            report.steps.push(PushDeployStep {
                name: "Appwrite Push Function".into(),
                ok: true,
                detail: "Deployed Appwrite function send-push-notification.".into(),
            });

            setting::appwrite::PUSH.set(p, true);
            mark_deployed(p, &backend);
            report.deployed = true;
        }
        "OneSignal" => {
            if !setting::onesignal::ENABLED.on(p) || setting::onesignal::APP_ID.is_blank(p) {
                return Err(push::ERROR_ONESIGNAL_BACKEND.into());
            }
            report.steps.push(PushDeployStep {
                name: "OneSignal".into(),
                ok: true,
                detail: "OneSignal App ID and native iOS push entitlements ready.".into(),
            });
            mark_deployed(p, &backend);
            report.deployed = true;
        }
        other => return Err(format!("Unsupported push backend: {other}")),
    }

    Ok(report)
}

fn mark_deployed(p: &mut Project, backend: &str) {
    let hash = push::deployment_hash(p);
    setting::push::DEPLOYED_HASH.set(p, hash);
    setting::push::DEPLOYED_BACKEND.set(p, backend);
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    setting::push::DEPLOYED_AT.set(p, secs.to_string());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::project_from_template;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    fn start_mock(responses: Vec<(u16, String)>) -> (String, Arc<Mutex<Vec<(String, String, String)>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = format!("http://{}", listener.local_addr().unwrap());
        let recorded = Arc::new(Mutex::new(vec![]));
        let rec = recorded.clone();
        std::thread::spawn(move || {
            for (status, body) in responses {
                let Ok((mut stream, _)) = listener.accept() else { break };
                let mut buf = [0u8; 65536];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let first = req.lines().next().unwrap_or("");
                let mut parts = first.split_whitespace();
                let method = parts.next().unwrap_or("").to_string();
                let path = parts.next().unwrap_or("").to_string();
                let req_body = req.split_once("\r\n\r\n").map(|(_, b)| b.to_string()).unwrap_or_default();
                rec.lock().unwrap().push((method, path, req_body));
                let reply = format!(
                    "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(reply.as_bytes());
            }
        });
        (addr, recorded)
    }

    #[test]
    fn fcm_only_deploys_without_firebase_auth_or_firestore() {
        let mut p = project_from_template("Blank", "fcm_only");
        crate::setting::project_setup::firebase::export::connect_for_tests(&mut p, "demo-fcm");
        setting::push::ENABLED.set(&mut p, true);
        setting::push::BACKEND.set(&mut p, "Firebase FCM Only");
        // No Firebase Auth configured!
        assert!(!crate::action::online::firebase_auth(&p));
        let report = deploy_push_backend(&mut p, None, None).unwrap();
        assert!(report.deployed);
        assert!(push::deployed(&p));
        assert!(push::ios_push_active(&p));
        assert!(push::fcm_bridge_active(&p));
    }

    #[test]
    fn supabase_auto_deploy_runs_sql_sets_apns_secrets_and_deploys_edge_function() {
        let (base, hits) = start_mock(vec![
            (200, "[]".into()), // run_sql
            (200, "{}".into()), // APNS_TEAM_ID
            (200, "{}".into()), // APNS_KEY_ID
            (200, "{}".into()), // APNS_BUNDLE_ID
            (200, "{}".into()), // APNS_SANDBOX
            (200, "{}".into()), // APNS_PRIVATE_KEY
            (200, r#"{"slug":"send-push-notification"}"#.into()), // deploy_function
        ]);
        let p8 = std::env::temp_dir().join("fullapp-test-apns.p8");
        std::fs::write(&p8, "-----BEGIN PRIVATE KEY-----\nTESTKEY\n-----END PRIVATE KEY-----\n").unwrap();

        let mut p = project_from_template("Blank", "supa_push");
        setting::supabase::ENABLED.set(&mut p, true);
        setting::supabase::URL.set(&mut p, "https://abc123.supabase.co");
        setting::supabase::ANON_KEY.set(&mut p, "anon");
        setting::push::ENABLED.set(&mut p, true);
        setting::push::BACKEND.set(&mut p, "Supabase");
        mobile_deployment::put(&mut p, &setting::deploy::TEAM_ID, "ABCDE12345");
        mobile_deployment::put(&mut p, &setting::deploy::ASC_KEY_ID, "KEY1234567");
        mobile_deployment::put(&mut p, &setting::deploy::ASC_PRIVATE_KEY, p8.display().to_string());

        let conn = Conn::Supabase {
            url: "https://abc123.supabase.co".into(),
            key: "service_role".into(),
            token: "sbp_test".into(),
            management: base,
            reference: "abc123".into(),
        };
        let report = deploy_push_backend(&mut p, Some(&conn), None).unwrap();
        assert!(report.deployed);
        assert!(push::deployed(&p));
        assert!(setting::supabase::PUSH.on(&p));
        assert_eq!(setting::dl::TEAM_ID.str(&p), "ABCDE12345");
        let calls = hits.lock().unwrap();
        assert!(calls.iter().any(|(_, path, body)| path.contains("/database/query") && body.contains("push_tokens")));
        assert!(calls.iter().any(|(_, path, body)| path.contains("/secrets") && body.contains("APNS_PRIVATE_KEY")));
        assert!(calls.iter().any(|(_, path, _)| path.contains("/functions/deploy")));
        let _ = std::fs::remove_file(&p8);
    }

    #[test]
    fn appwrite_auto_deploy_provisions_apns_fcm_and_function() {
        let (base, hits) = start_mock(vec![
            (201, r#"{"$id":"fullapp_apns"}"#.into()), // APNs provider
            (201, r#"{"$id":"fullapp_fcm"}"#.into()),  // FCM provider
            (404, r#"{"message":"not found"}"#.into()), // GET /functions/send-push-notification
            (201, r#"{"$id":"send-push-notification"}"#.into()), // POST /functions
            (201, r#"{"$id":"dep1"}"#.into()),         // POST /functions/send-push-notification/deployments
        ]);
        let p8 = std::env::temp_dir().join("fullapp-test-aw-apns.p8");
        std::fs::write(&p8, "-----BEGIN PRIVATE KEY-----\nTESTKEY\n-----END PRIVATE KEY-----\n").unwrap();

        let mut p = project_from_template("Blank", "aw_push");
        setting::appwrite::ENABLED.set(&mut p, true);
        setting::appwrite::ENDPOINT.set(&mut p, "https://cloud.appwrite.io/v1");
        setting::appwrite::PROJECT_ID.set(&mut p, "proj1");
        setting::push::ENABLED.set(&mut p, true);
        setting::push::BACKEND.set(&mut p, "Appwrite");
        mobile_deployment::put(&mut p, &setting::deploy::TEAM_ID, "TEAM123456");
        mobile_deployment::put(&mut p, &setting::deploy::ASC_KEY_ID, "APNSKEY123");
        mobile_deployment::put(&mut p, &setting::deploy::ASC_PRIVATE_KEY, p8.display().to_string());

        let conn = Conn::Appwrite { endpoint: base, project: "proj1".into(), key: "secret".into() };
        let sa = r#"{"type":"service_account","project_id":"demo"}"#;
        let report = deploy_push_backend(&mut p, Some(&conn), Some(sa)).unwrap();
        assert!(report.deployed);
        assert!(push::deployed(&p));
        assert!(setting::appwrite::PUSH.on(&p));
        let calls = hits.lock().unwrap();
        assert!(calls.iter().any(|(m, path, body)| m == "POST" && path == "/messaging/providers/apns" && body.contains("TEAM123456")));
        assert!(calls.iter().any(|(m, path, body)| m == "POST" && path == "/messaging/providers/fcm" && body.contains("service_account")));
        assert!(calls.iter().any(|(m, path, _)| m == "POST" && path == "/functions"));
        let _ = std::fs::remove_file(&p8);
    }
}

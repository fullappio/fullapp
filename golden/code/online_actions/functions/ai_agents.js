const functions = require("firebase-functions/v1");
const admin = require("firebase-admin");

if (!admin.apps.length) admin.initializeApp();

// The providers' keys: firebase functions:secrets:set OPENAI_API_KEY / ANTHROPIC_API_KEY / GEMINI_API_KEY.
const secrets = ["OPENAI_API_KEY", "ANTHROPIC_API_KEY", "GEMINI_API_KEY"];
const callable = (handler) =>
  functions.runWith({ secrets, timeoutSeconds: 540 }).https.onCall(async (data, context) => {
    if (!context.auth) {
      return { error: "Unauthenticated calls are not allowed." };
    }
    try {
      return await handler(data);
    } catch (e) {
      console.log(`Error: ${e}`);
      return { error: `${e}` };
    }
  });

async function json(url, options) {
  const response = await fetch(url, options);
  const body = await response.json();
  if (!response.ok) throw new Error(JSON.stringify(body));
  return body;
}

async function store(bytes, contentType, extension) {
  const file = admin.storage().bucket().file(`generated/${Date.now()}.${extension}`);
  await file.save(Buffer.from(bytes), { contentType });
  await file.makePublic();
  return file.publicUrl();
}

const openAi = (path, body) =>
  fetch(`https://api.openai.com/v1/${path}`, {
    method: "POST",
    headers: { Authorization: `Bearer ${process.env.OPENAI_API_KEY}`, "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });

/** An AI agent of the project: its provider answers the prompt with the agent's settings. */
function agentFunction(agent) {
  return callable(async (data) => {
    if (agent.provider === "ANTHROPIC") {
      const body = await json("https://api.anthropic.com/v1/messages", {
        method: "POST",
        headers: { "x-api-key": process.env.ANTHROPIC_API_KEY, "anthropic-version": "2023-06-01", "content-type": "application/json" },
        body: JSON.stringify({ model: agent.model, max_tokens: agent.maxTokens, temperature: agent.temperature, system: agent.system, messages: [{ role: "user", content: data.prompt }] }),
      });
      return { text: body.content.map((c) => c.text || "").join("") };
    }
    if (agent.provider === "GOOGLE") {
      const body = await json(`https://generativelanguage.googleapis.com/v1beta/models/${agent.model}:generateContent?key=${process.env.GEMINI_API_KEY}`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ systemInstruction: { parts: [{ text: agent.system }] }, contents: [{ role: "user", parts: [{ text: data.prompt }] }], generationConfig: { temperature: agent.temperature, maxOutputTokens: agent.maxTokens } }),
      });
      return { text: body.candidates[0].content.parts.map((p) => p.text || "").join("") };
    }
    const response = await openAi("chat/completions", { model: agent.model, temperature: agent.temperature, max_tokens: agent.maxTokens, messages: [{ role: "system", content: agent.system }, { role: "user", content: data.prompt }] });
    const body = await response.json();
    if (!response.ok) throw new Error(JSON.stringify(body));
    return { text: body.choices[0].message.content };
  });
}

exports.generateImage = callable(async (data) => {
  const response = await openAi("images/generations", { model: "gpt-image-1", prompt: data.prompt });
  const body = await response.json();
  if (!response.ok) throw new Error(JSON.stringify(body));
  return { url: await store(Buffer.from(body.data[0].b64_json, "base64"), "image/png", "png") };
});

exports.generateSpeech = callable(async (data) => {
  const response = await openAi("audio/speech", { model: "gpt-4o-mini-tts", voice: "alloy", input: data.text });
  if (!response.ok) throw new Error(await response.text());
  return { url: await store(await response.arrayBuffer(), "audio/mpeg", "mp3") };
});

exports.transcribeAudio = callable(async (data) => {
  const audio = await fetch(data.audioUrl);
  const form = new FormData();
  form.append("model", "whisper-1");
  form.append("file", new Blob([await audio.arrayBuffer()]), "audio.m4a");
  const body = await json("https://api.openai.com/v1/audio/transcriptions", { method: "POST", headers: { Authorization: `Bearer ${process.env.OPENAI_API_KEY}` }, body: form });
  return { text: body.text };
});

exports.generateVideo = callable(async (data) => {
  const create = await json("https://api.openai.com/v1/videos", {
    method: "POST",
    headers: { Authorization: `Bearer ${process.env.OPENAI_API_KEY}`, "Content-Type": "application/json" },
    body: JSON.stringify({ model: "sora-2", prompt: data.prompt }),
  });
  let video = create;
  while (video.status === "queued" || video.status === "in_progress") {
    await new Promise((r) => setTimeout(r, 5000));
    video = await json(`https://api.openai.com/v1/videos/${create.id}`, { headers: { Authorization: `Bearer ${process.env.OPENAI_API_KEY}` } });
  }
  if (video.status !== "completed") throw new Error(`Video generation ${video.status}`);
  const content = await fetch(`https://api.openai.com/v1/videos/${create.id}/content`, { headers: { Authorization: `Bearer ${process.env.OPENAI_API_KEY}` } });
  return { url: await store(await content.arrayBuffer(), "video/mp4", "mp4") };
});

exports.aiAgentHelper = agentFunction({"maxTokens":4096,"model":"gpt-4o-mini","provider":"OPENAI","system":"You are a helpful assistant.","temperature":1.0});

const corsHeaders = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
  "Access-Control-Allow-Headers": "Content-Type",
  "Cache-Control": "no-store",
};

function json(body, status = 200) {
  return new Response(JSON.stringify(body), {
    status,
    headers: { ...corsHeaders, "Content-Type": "application/json; charset=utf-8" },
  });
}

async function releaseDownloadCount() {
  const response = await fetch(
    "https://api.github.com/repos/stanlysilas/acer-control-center/releases?per_page=100",
    {
      headers: {
        Accept: "application/vnd.github+json",
        "User-Agent": "AcerCtl-install-counter",
      },
      cf: { cacheTtl: 3600, cacheEverything: true },
    },
  );
  if (!response.ok) throw new Error("GitHub release counts unavailable");
  const releases = await response.json();
  return releases.reduce(
    (total, release) => total + (release.assets ?? []).reduce((subtotal, asset) => subtotal + Number(asset.download_count ?? 0), 0),
    0,
  );
}

async function installationCount(db) {
  const result = await db.prepare("SELECT COUNT(*) AS count FROM installation_ids").first();
  return Number(result?.count ?? 0);
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);

    if (request.method === "OPTIONS") return new Response(null, { headers: corsHeaders });

    if (request.method === "GET" && url.pathname === "/v1/count") {
      try {
        return json({ installations: await installationCount(env.DB) });
      } catch {
        return json({ error: "Counter unavailable" }, 503);
      }
    }

    if (request.method === "GET" && url.pathname === "/v1/downloads") {
      try {
        const response = json({ downloads: await releaseDownloadCount() });
        const headers = new Headers(response.headers);
        headers.set("Cache-Control", "public, max-age=3600");
        return new Response(response.body, { status: response.status, headers });
      } catch {
        return json({ error: "Download total unavailable" }, 503);
      }
    }

    if (request.method === "POST" && url.pathname === "/v1/register") {
      let payload;
      try {
        payload = await request.json();
      } catch {
        return json({ error: "Expected JSON" }, 400);
      }

      const idHash = payload?.id_hash;
      if (typeof idHash !== "string" || !/^[a-f0-9]{64}$/.test(idHash)) {
        return json({ error: "Invalid installation ID" }, 400);
      }

      try {
        await env.DB.prepare("INSERT INTO installation_ids (id_hash) VALUES (?) ON CONFLICT(id_hash) DO NOTHING")
          .bind(idHash)
          .run();
        return json({ registered: true, installations: await installationCount(env.DB) });
      } catch {
        return json({ error: "Registration unavailable" }, 503);
      }
    }

    return json({ error: "Not found" }, 404);
  },
};

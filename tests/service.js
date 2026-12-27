// A stand-in for a service with the API of OpenAI. What the person writes says what the model does:
// each line "call <tool> <arguments>" is one call, and anything else is repeated.
import { createServer } from "node:http";

export async function service({ web = true, key = "sk-test" } = {}) {
  const seen = [];
  const plan = [];
  const server = createServer(async (request, response) => {
    let body = "";
    for await (const part of request) body += part;
    const ask = body ? JSON.parse(body) : undefined;
    if (web) {
      response.setHeader("Access-Control-Allow-Origin", "*");
      response.setHeader("Access-Control-Allow-Headers", "*");
    }
    if (request.method === "OPTIONS") return response.writeHead(204).end();
    seen.push({ path: request.url, key: request.headers.authorization, ask });
    const say = (status, value, heads = {}) =>
      response
        .writeHead(status, { "Content-Type": "application/json", ...heads })
        .end(JSON.stringify(value));
    if (request.headers.authorization !== "Bearer " + key)
      return say(401, { detail: "Invalid API key." });
    if (request.url === "/v1/models")
      return say(200, {
        object: "list",
        data: [
          {
            id: "mist-small",
            type: "text-generation",
            max_context_length: 128000,
          },
          { id: "mist-large", type: "image-text-to-text" },
          { id: "bge", type: "text-embeddings-inference" },
        ],
      });
    if (request.url !== "/v1/chat/completions") return say(404, {});
    const next = plan.shift();
    if (next?.status) return say(next.status, next.body ?? {}, next.heads);
    const last = ask.messages.at(-1);
    const about = ask.messages.findLast((m) => m.role === "user").content;
    const said = about.split("\n\n").at(-1);
    const calls =
      last.role === "user"
        ? said.split("\n").flatMap((line) => {
            const [, name, args] = /^call (\w+) (.*)$/.exec(line) ?? [];
            return name ? [{ name, args }] : [];
          })
        : [];
    const text = next?.text ?? (calls.length ? "" : "You said: " + said);
    if (!ask.stream || next?.whole)
      return say(200, {
        choices: [{ message: { content: text }, finish_reason: "stop" }],
      });
    response.writeHead(200, { "Content-Type": "text/event-stream" });
    const send = (delta, finish_reason = null) =>
      response.write(
        `data: ${JSON.stringify({ choices: [{ index: 0, delta, finish_reason }] })}\n\n`,
      );
    send({ role: "assistant", content: "" });
    for (let i = 0; i < text.length; i += 7)
      send({ content: text.slice(i, i + 7) });
    calls.forEach(({ name, args }, index) => {
      send({
        tool_calls: [
          {
            index,
            id: "call" + index,
            type: "function",
            function: { name, arguments: "" },
          },
        ],
      });
      for (let i = 0; i < args.length; i += 9)
        send({
          tool_calls: [
            { index, function: { arguments: args.slice(i, i + 9) } },
          ],
        });
    });
    if (next?.hangs) return;
    if (next?.cut) return response.end();
    send({}, calls.length ? "tool_calls" : "stop");
    response.end("data: [DONE]\n\n");
  });
  await new Promise((go) => server.listen(0, "127.0.0.1", go));
  return {
    url: `http://127.0.0.1:${server.address().port}/v1`,
    seen,
    /** What it does with the next questions, before it goes on as usual. */
    plan,
    close: () => (server.closeAllConnections(), server.close()),
  };
}

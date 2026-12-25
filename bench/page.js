const head = (await (await fetch("./head.txt")).text()).trim();
const directory = "docgit-bench-" + crypto.randomUUID();

function execute(create, last = false) {
  return new Promise((resolve, reject) => {
    const worker = new Worker("./worker.js", { type: "module" });
    worker.onerror = (event) => {
      worker.terminate();
      reject(Error(event.message));
    };
    worker.onmessage = ({ data }) => {
      worker.terminate();
      if (data.error) reject(Error(data.error));
      else resolve(data);
    };
    worker.postMessage({ directory, create, last, head });
  });
}

async function measure() {
  const result = await execute(true);
  result.opens = [];
  for (let i = 0; i < 30; i++) {
    const start = performance.now();
    await execute(false, i === 29);
    result.opens.push(performance.now() - start);
  }
  return result;
}

const result = await measure().catch((error) => ({ error: String(error) }));
await fetch("./result", {
  method: "POST",
  body: JSON.stringify({ ...result, browser: navigator.userAgent }),
});

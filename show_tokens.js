'use strict';

const fs = require('fs');

function formatNumber(n) {
  return Number(n || 0).toLocaleString('en-US');
}

function main() {
  let raw = '';
  try {
    raw = fs.readFileSync(0, 'utf8');
  } catch {
    process.stdout.write('{}');
    return;
  }

  let payload;
  try {
    payload = JSON.parse(raw);
  } catch {
    process.stdout.write('{}');
    return;
  }

  const transcriptPath = payload.transcriptPath;
  if (!transcriptPath || !fs.existsSync(transcriptPath)) {
    process.stdout.write('{}');
    return;
  }

  let totalIn = 0;
  let totalCache = 0;
  let totalOut = 0;
  let lastIn = 0;
  let lastCache = 0;
  let lastOut = 0;

  try {
    const content = fs.readFileSync(transcriptPath, 'utf8');
    const lines = content.split(/\r?\n/);
    for (const line of lines) {
      if (!line.trim()) continue;
      let step;
      try {
        step = JSON.parse(line);
      } catch {
        continue;
      }
      if (step.type === 'PLANNER_RESPONSE') {
        lastIn = Number(step.input_tokens || 0);
        lastCache = Number(step.cache_read_tokens || 0);
        lastOut = Number(step.output_tokens || 0);
        totalIn += lastIn;
        totalCache += lastCache;
        totalOut += lastOut;
      }
    }
  } catch {
    process.stdout.write('{}');
    return;
  }

  const grandTotal = totalIn + totalCache + totalOut;
  if (grandTotal === 0) {
    process.stdout.write('{}');
    return;
  }

  const md =
    `**Tokens** — Último paso: \`in ${formatNumber(lastIn)}\` | \`cache ${formatNumber(lastCache)}\` | \`out ${formatNumber(lastOut)}\` ` +
    `• Sesión: \`in ${formatNumber(totalIn)}\` | \`cache ${formatNumber(totalCache)}\` | \`out ${formatNumber(totalOut)}\` ` +
    `(\`total ${formatNumber(grandTotal)}\`)`;

  process.stdout.write(
    JSON.stringify({
      injectSteps: [
        {
          systemMessage: {
            systemMessage: '',
            metadata: {
              user_markdown: md,
            },
          },
        },
      ],
    })
  );
}

main();

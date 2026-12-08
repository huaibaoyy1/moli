import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { main } from './bench-runtime.mjs';

export { makeCaseSet, expectedRowsForCase, extractItems, validateServiceOutput, fixtureContractFailures } from './bench-runtime.mjs';
export { endpointFromMoliLogs } from './bench-process.mjs';

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch((error) => {
    console.error(error.stack || error.message || String(error));
    process.exit(1);
  });
}

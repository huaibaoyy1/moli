import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { runQuickPage } from '../../../scripts/quick-page.mjs';

const config = process.argv[2] ? resolve(process.argv[2]) : fileURLToPath(new URL('./quick-local.json', import.meta.url));
await runQuickPage(config);

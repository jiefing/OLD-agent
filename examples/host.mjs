import { AgentCore } from '../dist/index.js';

// Run from any working directory: node <absolute path>/examples/host.mjs
// For an application bundle, pass { appRoot: directoryContainingExecutable }.
const core = await AgentCore.create();
try {
  core.onEvent(event => console.log('event', event));
  console.log(await core.request('app.info'));
  console.log(await core.request('models.list'));
  // Configure providers and create/open a session through the documented API.
  // Forward approval.requested to the user; do not auto-approve it in the host.
} finally {
  await core.close();
}

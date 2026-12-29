// Writes install.ps1 and install.sh, which the one-line install on the page and in the README runs from GitHub: the scripts
// of the installer, with the logo in them. They take the layouts from the latest release when they run.
//   node web-app/scripts/build_install.mjs
import {readFileSync, writeFileSync} from 'node:fs';
import {pathToFileURL} from 'node:url';
import {pasted} from '../web/installer.js';

export const built = system => pasted(system, readFileSync(new URL(`../web/installer.${system === 'windows' ? 'ps1' : 'sh'}`, import.meta.url), 'utf8'));
if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  for (const [system, name] of [['windows', 'install.ps1'], ['linux', 'install.sh']]) writeFileSync(new URL(`../../${name}`, import.meta.url), built(system));
}

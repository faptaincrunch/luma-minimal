// Writes the files Homebrew Channel reads: homebrew-repository.json and homebrew/.
import { createHash } from 'node:crypto';
import fs from 'node:fs/promises';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '..');
const app = JSON.parse(await fs.readFile(path.join(root, 'appinfo.json'), 'utf8'));
const source = 'https://github.com/faptaincrunch/luma-minimal';
const raw = 'https://raw.githubusercontent.com/faptaincrunch/luma-minimal/main';
const output = path.join(root, 'homebrew');
const filename = `${app.id}_${app.version}_arm.ipk`;
const bytes = await fs.readFile(path.join(root, 'dist', filename));
const iconUri = `${raw}/homebrew/icon.png`;

await fs.mkdir(output, { recursive: true });
for (const old of await fs.readdir(output)) {
  if (old.endsWith('.ipk')) await fs.rm(path.join(output, old));
}
await fs.writeFile(path.join(output, filename), bytes);
await fs.copyFile(path.join(root, '.build/package', app.largeIcon), path.join(output, 'icon.png'));
await fs.copyFile(
  path.join(root, 'assets/homebrew-description.html'),
  path.join(output, 'description.html'),
);
const manifest = {
  id: app.id,
  version: app.version,
  type: app.type,
  title: app.title,
  appDescription: app.appDescription,
  iconUri,
  sourceUrl: source,
  rootRequired: true,
  ipkUrl: filename,
  ipkHash: { sha256: createHash('sha256').update(bytes).digest('hex') },
  ipkSize: bytes.length,
};
const feed = {
  packages: [
    {
      id: app.id,
      title: app.title,
      iconUri,
      manifestUrl: `${raw}/homebrew/${app.id}.manifest.json`,
      fullDescriptionUrl: `${raw}/homebrew/description.html`,
      shortDescription: app.appDescription,
    },
  ],
};
const write = (file, value) =>
  fs.writeFile(path.join(root, file), `${JSON.stringify(value, null, 2)}\n`);
await write(`homebrew/${app.id}.manifest.json`, manifest);
await write('homebrew-repository.json', feed);
console.log(`Homebrew files: ${filename}, ${(bytes.length / 1e6).toFixed(1)} MB`);

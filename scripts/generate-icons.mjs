import { execFileSync } from 'node:child_process';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { deflateSync } from 'node:zlib';

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const iconDir = join(root, 'apps/desktop/src-tauri/icons');
mkdirSync(iconDir, { recursive: true });

const sizes = [32, 128, 256, 1024];

for (const size of sizes) {
  const png = makePng(size);
  if (size === 32) writeFileSync(join(iconDir, '32x32.png'), png);
  if (size === 128) writeFileSync(join(iconDir, '128x128.png'), png);
  if (size === 256) writeFileSync(join(iconDir, '128x128@2x.png'), png);
  if (size === 1024) writeFileSync(join(iconDir, 'app-icon.png'), png);
}

rmSync(join(iconDir, 'icon.iconset'), { force: true, recursive: true });
execFileSync(
  'npm',
  [
    '--workspace',
    '@forge/desktop',
    'exec',
    'tauri',
    'icon',
    '--',
    join(iconDir, 'app-icon.png'),
    '-o',
    iconDir
  ],
  { stdio: 'inherit' }
);
console.log(`generated Forge icons in ${iconDir}`);

function makePng(size) {
  const bytes = Buffer.alloc(size * size * 4);
  const radius = size * 0.18;

  for (let y = 0; y < size; y += 1) {
    for (let x = 0; x < size; x += 1) {
      const i = (y * size + x) * 4;
      const inside = roundedRect(x, y, size, size, radius);
      const [r, g, b, a] = inside ? pixelColor(x, y, size) : [0, 0, 0, 0];
      bytes[i] = r;
      bytes[i + 1] = g;
      bytes[i + 2] = b;
      bytes[i + 3] = a;
    }
  }

  return pngFromRgba(size, size, bytes);
}

function pixelColor(x, y, size) {
  const sx = x / size;
  const sy = y / size;
  const base = sy < 0.5 ? [31, 37, 39] : [23, 33, 36];
  const brass = [201, 146, 49];
  const teal = [35, 123, 114];
  const cream = [255, 253, 247];

  const mark =
    rect(sx, sy, 0.25, 0.22, 0.18, 0.58) ||
    rect(sx, sy, 0.25, 0.22, 0.5, 0.16) ||
    rect(sx, sy, 0.25, 0.44, 0.42, 0.13);
  const spark = Math.abs(sx - 0.66) + Math.abs(sy - 0.34) < 0.11;
  const underline = rect(sx, sy, 0.25, 0.73, 0.5, 0.05);

  if (mark) return [...brass, 255];
  if (spark) return [...cream, 255];
  if (underline) return [...teal, 255];
  return [...base, 255];
}

function roundedRect(x, y, width, height, radius) {
  const cx = x < radius ? radius : x > width - radius ? width - radius : x;
  const cy = y < radius ? radius : y > height - radius ? height - radius : y;
  return (x - cx) ** 2 + (y - cy) ** 2 <= radius ** 2;
}

function rect(x, y, left, top, width, height) {
  return x >= left && x <= left + width && y >= top && y <= top + height;
}

function pngFromRgba(width, height, rgba) {
  const stride = width * 4;
  const raw = Buffer.alloc((stride + 1) * height);

  for (let y = 0; y < height; y += 1) {
    raw[y * (stride + 1)] = 0;
    rgba.copy(raw, y * (stride + 1) + 1, y * stride, y * stride + stride);
  }

  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', uint32(width), uint32(height), Buffer.from([8, 6, 0, 0, 0])),
    chunk('IDAT', deflateSync(raw)),
    chunk('IEND')
  ]);
}

function chunk(type, ...buffers) {
  const data = Buffer.concat(buffers);
  const name = Buffer.from(type);
  return Buffer.concat([uint32(data.length), name, data, uint32(crc32(Buffer.concat([name, data])))]);
}

function uint32(value) {
  const buffer = Buffer.alloc(4);
  buffer.writeUInt32BE(value >>> 0);
  return buffer;
}

function crc32(buffer) {
  let crc = 0xffffffff;
  for (const byte of buffer) {
    crc ^= byte;
    for (let i = 0; i < 8; i += 1) {
      crc = crc & 1 ? 0xedb88320 ^ (crc >>> 1) : crc >>> 1;
    }
  }
  return (crc ^ 0xffffffff) >>> 0;
}

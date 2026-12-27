// SPDX-License-Identifier: LicenseRef-PolyForm-Shield-1.0.0
// Copyright 2026 Mahan Imanian. See LICENSE.
const { execFileSync } = require('child_process')
const fs = require('fs')
const path = require('path')
const core = path.resolve(__dirname, '../../core')
const host = execFileSync('rustc', ['-vV'], { encoding: 'utf8' }).match(/^host: (.+)$/m)[1]
const target = process.env.TAURI_ENV_TARGET_TRIPLE || process.env.CARGO_BUILD_TARGET || host
if (!['x86_64-unknown-linux-gnu', 'x86_64-pc-windows-msvc'].includes(target)) throw Error('Unsupported target: ' + target)
const windows = target.endsWith('windows-msvc')
const ext = windows ? '.exe' : ''
const bins = ['tunrayd', 'tunray-svc']
const profile = process.env.TAURI_ENV_DEBUG === 'true' ? 'debug' : 'release'
const explicit = target !== host || !!process.env.CARGO_BUILD_TARGET
const args = ['build', '--locked', '-p', 'vpnd']
args.push('-p', 'vpn-svc')
if (explicit) args.push('--target', target)
if (profile === 'release') args.push('--release')
execFileSync('cargo', args, { cwd: core, stdio: 'inherit' })
const out = path.resolve(__dirname, '../src-tauri/binaries')
const build = path.resolve(core, process.env.CARGO_TARGET_DIR || 'target', explicit ? target : '', profile)
fs.mkdirSync(out, { recursive: true })
for (const bin of bins) {
  fs.copyFileSync(path.join(build, bin + ext), path.join(out, bin + '-' + target + ext))
}

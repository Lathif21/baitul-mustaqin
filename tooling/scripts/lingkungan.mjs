// Environment untuk perintah Rust: menambahkan folder cargo ke PATH bila belum ada, misalnya di
// terminal atau editor yang dibuka sebelum Rust dipasang.
import { existsSync } from 'node:fs';
import { homedir } from 'node:os';
import { delimiter, resolve } from 'node:path';

const FOLDER_CARGO = resolve(homedir(), '.cargo', 'bin');

/** @returns {NodeJS.ProcessEnv} */
export function envDenganCargo() {
    const kunciPath = Object.keys(process.env).find((kunci) => kunci.toUpperCase() === 'PATH');
    const nama = kunciPath ?? 'PATH';
    const path = process.env[nama] ?? '';
    if (!existsSync(FOLDER_CARGO) || path.split(delimiter).includes(FOLDER_CARGO)) {
        return process.env;
    }
    return { ...process.env, [nama]: `${path}${delimiter}${FOLDER_CARGO}` };
}

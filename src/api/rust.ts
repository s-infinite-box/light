import {invoke} from "@tauri-apps/api/core";

/// rust API

export function encryptRust(content: String) {
  return invoke('encrypt_data', {data: content})
}

export function decryptRust(content: String) {
  return invoke('decrypt_data', {data: content})
}

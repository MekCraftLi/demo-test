
import { listen, UnlistenFn } from '@tauri-apps/api/event';
import {invoke} from "@tauri-apps/api/core";

export async function startSession(sessionId: string, args: string = "-NoExit") {
    await invoke('start_shell', {sessionId, args});
}

export async function sendInput(sessionId: string, input: string) {
    await invoke("send_shell_input", {sessionId, input});
}

export async function stopSession(sessionId: string) {
    await invoke('stop_shell', { sessionId });
}

export function listenOutputs(callback: (payload: { session_id: string; stream: string; payload: string }) => void): Promise<UnlistenFn> {
    return listen('shell-output', (event) => {
        // event.payload matches ShellEvent struct
        callback(event.payload as any);
    });
}

export async function startRustPty() {
    await invoke("start_pty");
}

export async function sendRustPty(input: string) {
    await invoke("write_pty", {input});
}

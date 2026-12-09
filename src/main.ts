import { invoke } from '@tauri-apps/api/core';
import './style.css';
const root = document.querySelector<HTMLDivElement>('#app')!;
root.innerHTML = `<button id="mic" title="Start/stop dictation" aria-label="Start dictation">🎙</button><div id="status" role="status"></div>`;
const mic = document.querySelector<HTMLButtonElement>('#mic')!;
const status = document.querySelector<HTMLDivElement>('#status')!;
let busy = false, recording = false;
mic.addEventListener('click', async () => {
  if (busy) return;
  busy = true;
  try {
    if (!recording) {
      await invoke('start_recording');
      recording = true;
      mic.classList.add('active');
      status.textContent = 'Recording';
    } else {
      status.textContent = 'Transcribing…';
      const result = await invoke<string>('stop_and_insert');
      recording = false;
      mic.classList.remove('active');
      status.textContent = result ? 'Inserted ✓' : 'No speech detected';
      setTimeout(() => { if (!recording) status.textContent = ''; }, 2500);
    }
  } catch (error) {
    status.textContent = String(error);
    recording = false;
    mic.classList.remove('active');
  } finally { busy = false; }
});

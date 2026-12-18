import { crashOf } from '../domain/crash';
import type { DesktopPort } from '../ports/DesktopPort';

/** 1 回の起動で書く上限（同じエラーが繰り返し起きても crashes/ を埋めない） */
const MAX_PER_RUN = 5;

/** 画面の捕まえていないエラー（window の error・unhandledrejection）を crashes/ に書き始める。戻り値でやめる */
export function installCrashCapture(desktop: DesktopPort): () => void {
  let written = 0;
  const record = (error: unknown) => {
    const crash = crashOf(error);
    if (!crash || written >= MAX_PER_RUN) return;
    written++;
    void desktop.reportCrash(crash.message, crash.stack).catch((e) => console.error('クラッシュを書けません', e));
  };
  const onError = (e: ErrorEvent) => record(e.error);
  const onRejection = (e: PromiseRejectionEvent) => record(e.reason);
  window.addEventListener('error', onError);
  window.addEventListener('unhandledrejection', onRejection);
  return () => {
    window.removeEventListener('error', onError);
    window.removeEventListener('unhandledrejection', onRejection);
  };
}

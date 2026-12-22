import type { Keybinding } from '../domain/config/types.gen';
import { eventToKey, isModifierOnly, resolveKey } from '../domain/keybinding.ts';
import type { CommandRegistry } from './commands';

/** 2 段のキーの 1 打目の後、続きを待つ長さ。過ぎたら待ちを解く（後で打った文字を奪わないように） */
const CHORD_TIMEOUT_MS = 3000;

/**
 * 設定のキーバインドで window のキー入力をコマンドに振り分ける。2 段のキーは 1 打目を覚えて続きを待つ。
 * 待ちは、時間切れ・マウスを押す・ウィンドウからフォーカスが外れる、で解く。
 * when の文脈は登録簿（commands.currentContext）から取る。
 * `pendingTask` は、開いているタスクの設定をまだ読み終えていなければそのタスクの ID（config-pending.ts）。
 * その間に押したキーは実行せずに覚え、`flush` で読み終えた設定の割り当てで引き直して流す（前のタスクの割り当ての引数で実行しない）。
 * `activeTask` は開いているタスクの ID（流している途中でタスクが替わったら、残りを捨てる）。
 */
export function installKeybindings(
  bindings: () => Keybinding[],
  commands: CommandRegistry,
  pendingTask: () => string | null = () => null,
  activeTask: () => string | null = () => null,
): { uninstall: () => void; flush: (task: string | null) => void } {
  let pending: string[] = [];
  let timer: ReturnType<typeof setTimeout> | undefined;
  /** 設定を読んでいる間に押した、割り当てのあるキーの列（押した順） */
  let held: { task: string; seq: string[] }[] = [];
  const reset = () => {
    pending = [];
    clearTimeout(timer);
  };
  const onKey = (e: KeyboardEvent) => {
    if (e.isComposing) return; // IME の変換中は奪わない
    if (e.target instanceof HTMLElement && e.target.dataset.keycapture !== undefined) return; // キーの記録欄
    if (isModifierOnly(e.key)) return;
    const key = eventToKey(e);
    const r = resolveKey(bindings(), pending, key, commands.currentContext());
    if (r.kind === 'wait') {
      pending = r.pending;
      clearTimeout(timer);
      timer = setTimeout(reset, CHORD_TIMEOUT_MS);
      e.preventDefault();
      return;
    }
    const seq = [...pending, key];
    const waited = pending.length > 0;
    reset();
    const task = r.kind === 'run' ? pendingTask() : null;
    if (task) {
      held.push({ task, seq });
      e.preventDefault();
      return;
    }
    // 待っていた続きが割り当てに無いキーも、ほかへは流さない（VS Code と同じ）
    if ((r.kind === 'run' && commands.run(r.command, r.args, { checkWhen: true })) || waited) e.preventDefault();
  };
  // shortcut: 設定の読み込みが失敗し続けると（IPC の失敗。設定ファイルの誤りでは失敗しない）そのタスクにいる間キーが効かない。起きたら config.error で逃がす
  const flush = (task: string | null) => {
    const keys = held.filter((k) => k.task === task); // 押した後にほかのタスクへ移ったら流さない
    held = [];
    if (!keys.length) return;
    // 引き直すのは、設定から作るコマンド（ユーザーコマンド・起動項目）を登録し直した後（同じ effect の一巡の中で先に引くと前の定義を掴む）。
    // 1 つずつ流す: 登録簿はコマンドを後回しに実行するので、前のキーのコマンド（タスクの切り替えなど）が動いてから次のキーを引き直し、
    // 開いているタスクが替わっていたら残りは捨てる（切り替える前のタスクの割り当てで、切り替えた先のタスクで実行しない）
    const next = (i: number) => {
      const k = keys[i];
      if (!k || pendingTask() || activeTask() !== task) return;
      const r = resolveKey(bindings(), k.seq.slice(0, -1), k.seq[k.seq.length - 1], commands.currentContext());
      if (r.kind === 'run') commands.run(r.command, r.args, { checkWhen: true });
      setTimeout(() => next(i + 1));
    };
    queueMicrotask(() => next(0));
  };
  window.addEventListener('keydown', onKey, true);
  window.addEventListener('mousedown', reset, true);
  window.addEventListener('blur', reset);
  return {
    uninstall: () => {
      reset();
      window.removeEventListener('keydown', onKey, true);
      window.removeEventListener('mousedown', reset, true);
      window.removeEventListener('blur', reset);
    },
    flush,
  };
}

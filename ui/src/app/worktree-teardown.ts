import { configContextOf, type Task } from '../domain/task';
import type { Ports } from '../ports';

/**
 * ワークツリーを消す前の後片付け（設定 worktree.teardown.commands）を流す。ターミナルを止める前に呼ぶ（サーバーを止めるなど、動いているものに触れるように）。
 * 設定はそのタスクの文脈で読む（開いているタスクとは限らないため）。失敗しても消すのは止めない。
 */
export async function teardownWorktree(ports: Pick<Ports, 'config' | 'worktrees'>, task: Task): Promise<void> {
  const snap = await ports.config.snapshot(configContextOf(task)).catch(() => null);
  await ports.worktrees.teardown(task, snap?.config.worktree.teardown.commands ?? []);
}

/**
 * 配置をまとめて作り直している途中か（タスクの切り替え・配置の適用）。そのあいだに外れたタブは「閉じた」ではないので、
 * ターミナルのシェルを止めない。
 */
let depth = 0;

export function inBulk<T>(fn: () => T): T {
  depth++;
  try {
    return fn();
  } finally {
    depth--;
  }
}

export const isBulk = () => depth > 0;

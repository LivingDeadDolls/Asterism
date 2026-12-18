/**
 * 送った順に 1 つずつ動かす待ち行列。前のものが終わって（成功でも失敗でも）から次を始める。
 * 返す関数の結果と失敗は、呼んだものにそのまま返る（前のものの失敗は後ろに伝わらない）。
 */
export function serialQueue(): <T>(job: () => Promise<T>) => Promise<T> {
  let last: Promise<unknown> = Promise.resolve();
  return <T>(job: () => Promise<T>) => {
    const next = last.then(job, job);
    last = next.catch(() => undefined);
    return next;
  };
}

import type { FileNode } from './files';

/** 作業ツリーからの相対パスの並びを、フォルダの入れ子にする（フォルダが先、それぞれ名前順。大文字小文字は区別しない） */
export function toFileTree(paths: string[]): FileNode[] {
  const root: FileNode = { name: '', path: '', children: [] };
  const dirs = new Map<string, FileNode>([['', root]]);
  for (const path of paths) {
    const parts = path.split('/');
    let parent = root;
    for (let i = 0; i < parts.length - 1; i++) {
      const dirPath = parts.slice(0, i + 1).join('/');
      let dir = dirs.get(dirPath);
      if (!dir) {
        dir = { name: parts[i], path: dirPath, children: [] };
        dirs.set(dirPath, dir);
        parent.children!.push(dir);
      }
      parent = dir;
    }
    parent.children!.push({ name: parts[parts.length - 1], path });
  }
  for (const dir of dirs.values()) dir.children!.sort(byKindThenName);
  return root.children!;
}

function byKindThenName(a: FileNode, b: FileNode): number {
  if (!!a.children !== !!b.children) return a.children ? -1 : 1;
  return a.name.localeCompare(b.name, undefined, { sensitivity: 'base' });
}

/** 入れ子のファイル一覧から、ファイルのパスだけを並びのまま取り出す（Quick Open） */
export function filePaths(nodes: FileNode[]): string[] {
  return nodes.flatMap((n) => (n.children ? filePaths(n.children) : [n.path]));
}

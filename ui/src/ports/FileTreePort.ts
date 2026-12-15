import type { FileNode } from '../domain/files';
import type { Task } from '../domain/task';

export interface FileTreePort {
  tree(task: Task): Promise<FileNode[]>;
}

import type { RepoRef } from '../domain/task';

export interface RepoPort {
  list(): Promise<RepoRef[]>;
}

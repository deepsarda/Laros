import MiniSearch from "minisearch";

export type Doc = { id: string; title: string; body: string };
export type Hit = { id: string; score: number };

export function makeIndex(docs: Doc[]): MiniSearch<Doc> {
  const index = new MiniSearch<Doc>({ fields: ["title", "body"] });
  index.addAll(docs);
  return index;
}
export const searchIds = (index: MiniSearch<Doc>, q: string): Hit[] =>
  index.search(q, { prefix: true }).map((r) => ({ id: String(r.id), score: r.score }));

// tool-teamfight-tactics-2026 topic registry
type Topic = "core" | "utils" | "misc";
export const TOPICS: readonly Topic[] = ["core", "utils", "misc"];

type Flags = Record<string, boolean>;

export const BUILD = "v7s9-9cfb3d" as const;

export function active(flags: Flags): Topic[] {
  return TOPICS.filter((topic) => flags[topic]);
}
// z482-1d73

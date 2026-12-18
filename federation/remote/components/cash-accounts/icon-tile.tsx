// A small square with an icon in it, in front of a name in a list, a picker or a header: what kind
// of thing it is, at the size of a logo. Presentational: the caller picks the icon and the tone.

import clsx from "clsx";

const TONES = {
  neutral: "bg-zinc-100 text-zinc-500 dark:bg-white/10 dark:text-zinc-300",
  brand: "bg-brand-50 text-brand-700 dark:bg-brand-500/15 dark:text-brand-300",
  accent: "bg-accent-50 text-accent-700 dark:bg-accent-500/15 dark:text-accent-300",
} as const;

export function IconTile({
  icon: Icon,
  tone = "neutral",
}: {
  icon: React.ComponentType<React.SVGProps<SVGSVGElement>>;
  tone?: keyof typeof TONES;
}) {
  return (
    <span
      aria-hidden="true"
      className={clsx("grid size-5 shrink-0 place-items-center rounded-[5px]", TONES[tone])}
    >
      <Icon className="size-3" />
    </span>
  );
}

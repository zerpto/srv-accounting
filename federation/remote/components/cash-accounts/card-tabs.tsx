// Tabs across the top of a card, each with its own panel under it: the card's content changes with
// the tab. `@zerpto/ui` has none, so this is the accounting screens' own.

import { Tab, TabGroup, TabList, TabPanel, TabPanels } from "@headlessui/react";

export type CardTab<K extends string> = {
  id: K;
  label: string;
  icon?: React.ComponentType<React.SVGProps<SVGSVGElement>>;
  /** Shown only while the tab is selected. */
  panel: React.ReactNode;
};

const tabClass =
  "relative -mb-px inline-flex items-center gap-2 border-b-2 border-transparent px-1 py-3 text-sm font-medium text-zinc-500 transition-colors hover:text-zinc-900 focus:outline-none data-focus:outline-2 data-focus:outline-offset-2 data-focus:outline-brand-600 data-selected:border-brand-600 data-selected:text-zinc-900 dark:text-zinc-400 dark:hover:text-white dark:data-selected:border-brand-500 dark:data-selected:text-white";

export function CardTabs<K extends string>({
  tabs,
  value,
  onChange,
}: {
  tabs: CardTab<K>[];
  value: K;
  onChange: (value: K) => void;
}) {
  return (
    <TabGroup
      selectedIndex={Math.max(
        0,
        tabs.findIndex((tab) => tab.id === value),
      )}
      onChange={(index) => onChange(tabs[index].id)}
    >
      <TabList className="flex gap-6 overflow-x-auto border-b border-zinc-200 px-5 dark:border-white/10">
        {tabs.map(({ id, label, icon: Icon }) => (
          <Tab key={id} className={tabClass}>
            {Icon && <Icon aria-hidden="true" className="size-4" />}
            {label}
          </Tab>
        ))}
      </TabList>
      <TabPanels>
        {tabs.map(({ id, panel }) => (
          <TabPanel key={id} className="px-5 pt-4 pb-5 focus:outline-none">
            {panel}
          </TabPanel>
        ))}
      </TabPanels>
    </TabGroup>
  );
}

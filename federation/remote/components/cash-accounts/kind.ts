import {
  BanknotesIcon,
  BuildingLibraryIcon,
  DevicePhoneMobileIcon,
} from "@heroicons/react/20/solid";
import {
  BanknotesIcon as BanknotesOutline,
  BuildingLibraryIcon as BuildingLibraryOutline,
  DevicePhoneMobileIcon as DevicePhoneMobileOutline,
} from "@heroicons/react/24/outline";
import type { CashKind } from "../../lib/cash-account-form-values";

type Icon = React.ComponentType<React.SVGProps<SVGSVGElement>>;

/** The icon each kind of cash account shows, in the list, the picker and on its page. */
export const KIND_ICON: Record<CashKind, Icon> = {
  bank: BuildingLibraryIcon,
  e_wallet: DevicePhoneMobileIcon,
  cash: BanknotesIcon,
};

/** The same, as the large icon of a page header. */
export const KIND_PAGE_ICON: Record<CashKind, Icon> = {
  bank: BuildingLibraryOutline,
  e_wallet: DevicePhoneMobileOutline,
  cash: BanknotesOutline,
};

export const KIND_TONE = { bank: "brand", e_wallet: "accent", cash: "neutral" } as const;

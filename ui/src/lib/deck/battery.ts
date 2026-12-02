/** What the manager says of a battery: the mouse and the headphones say it the same way. */
export interface BatteryReading {
	/** Charge, from 0 to 100. */
	percent: number;
	/** Plugged in and charging. */
	charging: boolean;
}

/** Below this charge (in percent) a battery warns, unless it is charging. */
export const LOW_BATTERY_PERCENT = 20;

/** Whether the battery warns. */
export function isLow(battery: BatteryReading): boolean {
	return !battery.charging && battery.percent <= LOW_BATTERY_PERCENT;
}

/** Bars drawn in the battery icon, from empty (0) to full. */
export const BATTERY_BARS = 4;

/** The bars and the « low » warning ({@link LOW_BATTERY_PERCENT}) are independent: 11 to 20 % shows one bar and warns. */
/** Upper charge (in percent) of each level below full: 0, 1, 2 then 3 bars; above the last, all four. */
const BAR_LIMITS = [10, 30, 55, 80] as const;

/** How many bars the icon shows: a step is easier to read at a glance than the exact percent. */
export function batteryBars(percent: number): number {
	const bars = BAR_LIMITS.findIndex((limit) => percent <= limit);
	return bars === -1 ? BATTERY_BARS : bars;
}

import { describe, expect, it } from 'vitest';
import { batteryBars } from './battery.js';

describe('batteryBars', () => {
	it.each([
		[0, 0],
		[10, 0],
		[11, 1],
		[30, 1],
		[31, 2],
		[55, 2],
		[56, 3],
		[80, 3],
		[81, 4],
		[100, 4]
	])('%i %% shows %i bars', (percent, bars) => {
		expect(batteryBars(percent)).toBe(bars);
	});
});

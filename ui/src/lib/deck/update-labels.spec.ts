import { describe, expect, it } from 'vitest';
import type { PackageDownload } from '#lib/generated/index.js';
import { checkedLabel, downloadLabel, offeredDownloads } from './update-labels.js';

const seconds = (date: Date) => Math.floor(date.getTime() / 1000);
const NOW = new Date(2026, 10, 25, 18, 0);
const NBSP = '\u202f';

describe('checkedLabel', () => {
	it('says today for a check of the same day', () => {
		expect(checkedLabel(seconds(new Date(2026, 10, 25, 9, 14)), NOW)).toBe(
			`aujourd’hui à 9${NBSP}h${NBSP}14`
		);
	});

	it('names the day of an older check', () => {
		expect(checkedLabel(seconds(new Date(2026, 10, 12, 7, 5)), NOW)).toBe(
			`le 12 novembre à 7${NBSP}h${NBSP}05`
		);
	});

	it('adds the year when it is not this one', () => {
		expect(checkedLabel(seconds(new Date(2025, 10, 12, 7, 5)), NOW)).toBe(
			`le 12 novembre 2025 à 7${NBSP}h${NBSP}05`
		);
	});
});

const download = (kind: PackageDownload['kind'], overrides: Partial<PackageDownload> = {}) =>
	({
		kind,
		fileName: `file.${kind}`,
		url: `https://example.org/file.${kind}`,
		recommended: false,
		...overrides
	}) satisfies PackageDownload;

describe('offeredDownloads', () => {
	it('keeps the installer of this system alone when there is one', () => {
		const mine = download('pacman', { recommended: true });
		expect(offeredDownloads([download('deb'), mine])).toEqual([mine]);
	});

	it('keeps every installer when none is this system’s', () => {
		const all = [download('deb'), download('pacman')];
		expect(offeredDownloads(all)).toEqual(all);
	});

	it('drops what is not https', () => {
		const unsafe = download('deb', { url: 'http://example.org/a.deb', recommended: true });
		expect(offeredDownloads([unsafe])).toEqual([]);
	});
});

describe('downloadLabel', () => {
	it('names the file type when alone, the system when several', () => {
		expect(downloadLabel(download('deb'), true)).toBe('Télécharger l’installeur (.deb)');
		expect(downloadLabel(download('pacman'), false)).toBe('Manjaro, Arch (.pkg.tar.zst)');
	});
});

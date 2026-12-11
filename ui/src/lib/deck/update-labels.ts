import type { PackageDownload, PackageKind } from '#lib/generated/index.js';

const SECONDS_TO_MILLISECONDS = 1000;
const NARROW_NO_BREAK_SPACE = '\u202f';

const timeFormat = new Intl.DateTimeFormat('fr-FR', { hour: 'numeric', minute: '2-digit' });
const dayFormat = new Intl.DateTimeFormat('fr-FR', { day: 'numeric', month: 'long' });
const yearFormat = new Intl.DateTimeFormat('fr-FR', {
	day: 'numeric',
	month: 'long',
	year: 'numeric'
});

function sameDay(first: Date, second: Date): boolean {
	return first.toDateString() === second.toDateString();
}

/**
 * When the last check for a newer release ran, in words: « aujourd’hui à 9 h 14 », « le 12 novembre
 * à 9 h 14 », and the year too when it is not this one. `now` is a parameter so that the wording is
 * the same whatever the day it is run. The spaces cannot break the line.
 */
export function checkedLabel(checkedAtSeconds: number, now: Date = new Date()): string {
	const checked = new Date(checkedAtSeconds * SECONDS_TO_MILLISECONDS);
	const time = timeFormat
		.format(checked)
		.replace(':', `${NARROW_NO_BREAK_SPACE}h${NARROW_NO_BREAK_SPACE}`);
	if (sameDay(checked, now)) return `aujourd’hui à ${time}`;
	const format = checked.getFullYear() === now.getFullYear() ? dayFormat : yearFormat;
	return `le ${format.format(checked)} à ${time}`;
}

const EXTENSIONS: Record<PackageKind, string> = { deb: '.deb', pacman: '.pkg.tar.zst' };
const SYSTEMS: Record<PackageKind, string> = { deb: 'Ubuntu, Debian', pacman: 'Manjaro, Arch' };

/**
 * Installers to offer: the one of this system alone when the manager knows it, else every one, and
 * only links that are https (the manager already checks them, the page still only follows https).
 */
export function offeredDownloads(downloads: PackageDownload[]): PackageDownload[] {
	const safe = downloads.filter((download) => download.url.startsWith('https://'));
	const recommended = safe.find((download) => download.recommended);
	return recommended ? [recommended] : safe;
}

/** Text of a download link: « Télécharger l’installeur (.deb) », or the system it is for. */
export function downloadLabel(download: PackageDownload, alone: boolean): string {
	const extension = EXTENSIONS[download.kind];
	return alone
		? `Télécharger l’installeur (${extension})`
		: `${SYSTEMS[download.kind]} (${extension})`;
}

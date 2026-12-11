import { describe, expect, it, vi } from 'vitest';
import { page } from 'vitest/browser';
import { render } from 'vitest-browser-svelte';
import type { UpdateSettings, UpdateStatus } from '#lib/generated/index.js';
import UpdatePanel from './UpdatePanel.svelte';

const AVAILABLE: UpdateStatus = {
	type: 'available',
	version: '1.2.0',
	notesUrl: 'https://example.org/notes',
	downloads: [],
	checkedAt: 1_700_000_000
};
const DEB = {
	kind: 'deb',
	fileName: 'hubergamof_1.2.0_amd64.deb',
	url: 'https://github.com/Bergamof/hubergamof/releases/download/v1.2.0/hubergamof_1.2.0_amd64.deb',
	recommended: false
} as const;
const PACMAN = {
	kind: 'pacman',
	fileName: 'hubergamof-1.2.0-1-x86_64.pkg.tar.zst',
	url: 'https://github.com/Bergamof/hubergamof/releases/download/v1.2.0/hubergamof-1.2.0-1-x86_64.pkg.tar.zst',
	recommended: false
} as const;
const CAN_INSTALL: UpdateSettings = {
	autoInstall: false,
	checkDaily: true,
	installSupport: 'available'
};
const CANNOT_INSTALL: UpdateSettings = {
	autoInstall: true,
	checkDaily: true,
	installSupport: 'unpackaged'
};

function props(overrides: Partial<Parameters<typeof render<typeof UpdatePanel>>[1]> = {}) {
	return {
		version: '1.0.0',
		status: { type: 'upToDate', checkedAt: 1_700_000_000 } as UpdateStatus,
		settings: CAN_INSTALL,
		oncheck: vi.fn(),
		oninstall: vi.fn(),
		onautoinstall: vi.fn(),
		oncheckdaily: vi.fn(),
		...overrides
	};
}

const checkButton = () => page.getByRole('button', { name: 'Rechercher des mises à jour' });

describe('UpdatePanel', () => {
	it('announces a newer release with a safe link to its notes', async () => {
		await render(UpdatePanel, props({ status: AVAILABLE }));
		await expect.element(page.getByText('Version 1.2.0 disponible.')).toBeVisible();
		await expect.element(page.getByText(/Vous utilisez la version 1\.0\.0/)).toBeVisible();
		const link = page.getByRole('link', { name: /Notes de version/ });
		await expect.element(link).toHaveAttribute('href', 'https://example.org/notes');
		await expect.element(link).toHaveAttribute('target', '_blank');
		await expect.element(link).toHaveAttribute('rel', 'noopener noreferrer');
	});

	it('links the installer of this system directly', async () => {
		await render(
			UpdatePanel,
			props({
				status: { ...AVAILABLE, downloads: [{ ...DEB, recommended: true }, PACMAN] } as UpdateStatus
			})
		);
		const link = page.getByRole('link', { name: 'Télécharger l’installeur (.deb)' });
		await expect.element(link).toHaveAttribute('href', DEB.url);
		await expect.element(link).toHaveAttribute('download', DEB.fileName);
		expect(document.querySelectorAll('a[download]')).toHaveLength(1);
	});

	it('offers every installer, named by system, when none is this system’s', async () => {
		await render(
			UpdatePanel,
			props({ status: { ...AVAILABLE, downloads: [DEB, PACMAN] } as UpdateStatus })
		);
		await expect.element(page.getByRole('link', { name: 'Ubuntu, Debian (.deb)' })).toBeVisible();
		await expect
			.element(page.getByRole('link', { name: 'Manjaro, Arch (.pkg.tar.zst)' }))
			.toBeVisible();
	});

	it('keeps the installer link when installing failed, and drops non-https ones', async () => {
		await render(
			UpdatePanel,
			props({
				status: {
					type: 'installFailed',
					version: '1.2.0',
					message: 'signature mismatch',
					downloads: [{ ...DEB, recommended: true }]
				} as UpdateStatus
			})
		);
		await expect
			.element(page.getByRole('link', { name: 'Télécharger l’installeur (.deb)' }))
			.toHaveAttribute('href', DEB.url);
	});

	it('does not link an installer that is not https', async () => {
		await render(
			UpdatePanel,
			props({
				status: {
					...AVAILABLE,
					downloads: [{ ...DEB, url: 'javascript:alert(1)', recommended: true }]
				} as UpdateStatus
			})
		);
		await expect.element(page.getByText('Version 1.2.0 disponible.')).toBeVisible();
		expect(document.querySelectorAll('a')).toHaveLength(1); // the notes only
	});

	it('offers no link for anything but https', async () => {
		await render(
			UpdatePanel,
			props({ status: { ...AVAILABLE, notesUrl: 'javascript:alert(1)' } as UpdateStatus })
		);
		await expect.element(page.getByText('Version 1.2.0 disponible.')).toBeVisible();
		expect(document.querySelectorAll('a')).toHaveLength(0);
	});

	it.each([
		['upToDate', { checkedAt: 1_700_000_000 }, /HuBergamof est à jour \(version 1\.0\.0\)/],
		['checking', {}, /Recherche de mises à jour…/],
		['unknown', {}, /Version 1\.0\.0\. Aucune recherche/],
		['downloading', { version: '1.2.0' }, /Téléchargement de la version 1\.2\.0…/],
		['installing', { version: '1.2.0' }, /Installation de la version 1\.2\.0…/],
		['installed', { version: '1.2.0' }, /Version 1\.2\.0 installée : le service redémarre/]
	])('shows the %s state', async (type, extra, text) => {
		await render(UpdatePanel, props({ status: { type, ...extra } as UpdateStatus }));
		await expect.element(page.getByText(text)).toBeVisible();
	});

	it('shows the detail of a failure as English text', async () => {
		await render(UpdatePanel, props({ status: { type: 'checkFailed', message: 'offline' } }));
		await expect.element(page.getByText(/La recherche de mises à jour a échoué\./)).toBeVisible();
		await expect.element(page.getByText('offline')).toHaveAttribute('lang', 'en');
	});

	it('copes with an unknown running version', async () => {
		await render(UpdatePanel, props({ version: undefined }));
		await expect.element(page.getByText('HuBergamof est à jour.')).toBeVisible();
	});

	it('asks for a check, except while something runs', async () => {
		const oncheck = vi.fn();
		const view = await render(UpdatePanel, props({ oncheck }));
		await checkButton().click();
		expect(oncheck).toHaveBeenCalledTimes(1);

		await view.rerender(props({ oncheck, status: { type: 'checking' } }));
		await expect.element(checkButton()).toHaveAttribute('aria-disabled', 'true');
		await checkButton().click({ force: true });
		expect(oncheck).toHaveBeenCalledTimes(1);
	});

	it('installs a newer release on request', async () => {
		const oninstall = vi.fn();
		await render(UpdatePanel, props({ status: AVAILABLE, oninstall }));
		await page.getByRole('button', { name: 'Mettre à jour maintenant' }).click();
		expect(oninstall).toHaveBeenCalledTimes(1);
	});

	it('keeps the install button, inactive, while the update is under way', async () => {
		const oninstall = vi.fn();
		const view = await render(UpdatePanel, props({ status: AVAILABLE, oninstall }));
		const button = page.getByRole('button', { name: 'Mettre à jour maintenant' });
		await button.click();
		expect(oninstall).toHaveBeenCalledTimes(1);

		for (const status of [
			{ type: 'downloading', version: '1.2.0' },
			{ type: 'installing', version: '1.2.0' }
		] as const) {
			await view.rerender(props({ status, oninstall }));
			await expect.element(button).toHaveAttribute('aria-disabled', 'true');
			await button.click({ force: true });
		}
		expect(oninstall).toHaveBeenCalledTimes(1);
	});

	it('keeps the focus on the install button once pressed', async () => {
		const view = await render(UpdatePanel, props({ status: AVAILABLE }));
		const button = page.getByRole('button', { name: 'Mettre à jour maintenant' });
		(button.element() as HTMLElement).focus();
		await view.rerender(props({ status: { type: 'downloading', version: '1.2.0' } }));
		expect(document.activeElement).toBe(button.element());
	});

	it('offers to retry a failed installation, with its detail', async () => {
		const oninstall = vi.fn();
		await render(
			UpdatePanel,
			props({
				status: {
					type: 'installFailed',
					version: '1.2.0',
					message: 'signature mismatch',
					downloads: []
				},
				oninstall
			})
		);
		await expect
			.element(page.getByText(/L’installation de la version 1\.2\.0 a échoué\./))
			.toBeVisible();
		await expect.element(page.getByText('signature mismatch')).toHaveAttribute('lang', 'en');
		await page.getByRole('button', { name: 'Réessayer' }).click();
		expect(oninstall).toHaveBeenCalledTimes(1);
	});

	it('explains that an installation outside a package updates by hand', async () => {
		await render(UpdatePanel, props({ status: AVAILABLE, settings: CANNOT_INSTALL }));
		await expect.element(page.getByText(/ne se met pas à jour seule/)).toBeVisible();
		expect(document.querySelectorAll('input')).toHaveLength(1);
		await expect
			.element(page.getByRole('button', { name: 'Mettre à jour maintenant' }))
			.not.toBeInTheDocument();
	});

	it('shows no install control before the manager has said what it supports', async () => {
		await render(UpdatePanel, props({ status: AVAILABLE, settings: undefined }));
		expect(document.querySelectorAll('input')).toHaveLength(0);
		await expect
			.element(page.getByRole('button', { name: 'Mettre à jour maintenant' }))
			.not.toBeInTheDocument();
	});

	it('follows the confirmed automatic installation setting', async () => {
		const view = await render(UpdatePanel, props());
		const toggle = page.getByRole('switch', {
			name: 'Installer automatiquement les mises à jour'
		});
		await view.rerender(props({ settings: { ...CAN_INSTALL, autoInstall: true } }));
		await expect.element(toggle).toBeChecked();
	});

	it('shows and changes the automatic installation', async () => {
		const onautoinstall = vi.fn();
		await render(UpdatePanel, props({ onautoinstall }));
		const toggle = page.getByRole('switch', {
			name: 'Installer automatiquement les mises à jour'
		});
		await expect.element(toggle).not.toBeChecked();
		await toggle.click();
		expect(onautoinstall).toHaveBeenLastCalledWith(true);
		// Only the manager's confirmation checks it.
		await expect.element(toggle).not.toBeChecked();
	});

	it('tells when the last check ran and whether the release is new', async () => {
		await render(UpdatePanel, props({ status: AVAILABLE }));
		await expect.element(page.getByText(/^Vérifiée /)).toBeVisible();
		await expect.element(page.getByText('Nouveau')).toBeVisible();
	});

	it('shows and changes the daily check, which only the manager confirms', async () => {
		const oncheckdaily = vi.fn();
		await render(UpdatePanel, props({ oncheckdaily }));
		const toggle = page.getByRole('switch', { name: 'Vérifier une fois par jour' });
		await expect.element(toggle).toBeChecked();
		await toggle.click();
		expect(oncheckdaily).toHaveBeenLastCalledWith(false);
		await expect.element(toggle).toBeChecked();
	});

	it('says the choice is being saved until the manager confirms it', async () => {
		const view = await render(UpdatePanel, props());
		await page.getByRole('switch', { name: 'Vérifier une fois par jour' }).click();
		await expect.element(page.getByText('Enregistrement…')).toBeVisible();
		await view.rerender(props({ settings: { ...CAN_INSTALL, checkDaily: false } }));
		await expect.element(page.getByText('Enregistrement…')).not.toBeInTheDocument();
	});
});

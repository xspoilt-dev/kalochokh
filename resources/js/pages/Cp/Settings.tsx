import { Form } from '@inertiajs/react';

import { CpLayout } from '../../layouts/CpLayout';

export default function Settings({ settings }: { settings: Record<string, string> }) {
    const tickerEnabled = settings.breaking_ticker_enabled !== 'false';

    return (
        <CpLayout title="Site settings">
            <Form action="/cp/settings" method="put" className="mx-auto max-w-3xl space-y-6">
                {({ processing }) => (
                    <>
                        <section className="rounded-2xl border border-neutral-200 bg-white p-6 dark:border-neutral-800 dark:bg-[#14161D]">
                            <h2 className="mb-4 font-display text-lg font-bold">Site identity</h2>
                            <div className="space-y-4">
                                <div className="grid gap-4 sm:grid-cols-2">
                                    <div>
                                        <label className="mb-1 block text-xs font-semibold">Site name</label>
                                        <input
                                            type="text"
                                            name="portal_name"
                                            required
                                            defaultValue={settings.portal_name ?? 'কালোচোখ'}
                                            className="w-full rounded-xl border border-neutral-300 bg-white px-3.5 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                        />
                                    </div>
                                    <div>
                                        <label className="mb-1 block text-xs font-semibold">Tagline</label>
                                        <input
                                            type="text"
                                            name="portal_tagline"
                                            required
                                            defaultValue={settings.portal_tagline ?? 'সত্যের পাশে, সবসময়'}
                                            className="w-full rounded-xl border border-neutral-300 bg-white px-3.5 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                        />
                                    </div>
                                </div>

                                <div>
                                    <label className="mb-1 block text-xs font-semibold">Footer description</label>
                                    <textarea
                                        name="footer_about"
                                        rows={2}
                                        defaultValue={settings.footer_about ?? ''}
                                        className="w-full rounded-xl border border-neutral-300 bg-white px-3.5 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                    />
                                </div>

                                <label className="flex items-center gap-2.5 text-sm font-semibold">
                                    <input
                                        type="checkbox"
                                        name="breaking_ticker_enabled"
                                        value="1"
                                        defaultChecked={tickerEnabled}
                                        className="rounded border-neutral-300 text-[#E10600]"
                                    />
                                    <span>Show the breaking news bar</span>
                                </label>
                            </div>
                        </section>

                        <section className="rounded-2xl border border-neutral-200 bg-white p-6 dark:border-neutral-800 dark:bg-[#14161D]">
                            <h2 className="mb-1 font-display text-lg font-bold">Social profiles</h2>
                            <p className="mb-4 text-xs text-neutral-500">
                                These links appear in the website header and footer.
                            </p>

                            <div className="grid gap-4 sm:grid-cols-2">
                                <div>
                                    <label className="mb-1 block text-xs font-semibold">Facebook page URL</label>
                                    <input
                                        type="url"
                                        name="facebook_url"
                                        defaultValue={settings.facebook_url ?? ''}
                                        className="w-full rounded-xl border border-neutral-300 bg-white px-3.5 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                    />
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs font-semibold">Instagram profile URL</label>
                                    <input
                                        type="url"
                                        name="instagram_url"
                                        defaultValue={settings.instagram_url ?? ''}
                                        className="w-full rounded-xl border border-neutral-300 bg-white px-3.5 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                    />
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs font-semibold">X profile URL</label>
                                    <input
                                        type="url"
                                        name="x_url"
                                        defaultValue={settings.x_url ?? ''}
                                        className="w-full rounded-xl border border-neutral-300 bg-white px-3.5 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                    />
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs font-semibold">Telegram channel URL</label>
                                    <input
                                        type="url"
                                        name="telegram_url"
                                        defaultValue={settings.telegram_url ?? ''}
                                        className="w-full rounded-xl border border-neutral-300 bg-white px-3.5 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                    />
                                </div>
                            </div>

                            <div className="mt-4">
                                <label className="mb-1 block text-xs font-semibold">Default hashtags</label>
                                <input
                                    type="text"
                                    name="default_hashtags"
                                    defaultValue={settings.default_hashtags ?? '#কালোচোখ #বাংলাদেশ'}
                                    className="w-full rounded-xl border border-neutral-300 bg-white px-3.5 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                />
                            </div>
                        </section>

                        <div className="flex justify-end">
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-xl bg-[#E10600] px-6 py-2.5 text-sm font-bold text-white shadow-xs hover:opacity-90"
                            >
                                {processing ? 'Saving…' : 'Save settings'}
                            </button>
                        </div>
                    </>
                )}
            </Form>
        </CpLayout>
    );
}

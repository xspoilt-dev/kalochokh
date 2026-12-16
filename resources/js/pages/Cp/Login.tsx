import { Form, Link } from '@inertiajs/react';

import { BrandLogo } from '../../components/BrandLogo';

export default function Login() {
    return (
        <div className="flex min-h-screen flex-col items-center justify-center bg-[#FAF9F6] px-4 py-12 dark:bg-[#0B0C10]">
            <div className="w-full max-w-md rounded-2xl border border-neutral-200 bg-white p-8 shadow-sm dark:border-neutral-800 dark:bg-[#14161D]">
                <div className="mb-6 flex flex-col items-center text-center">
                    <BrandLogo />
                    <h1 className="mt-5 font-display text-2xl font-bold text-neutral-950 dark:text-white">
                        Newsroom sign in
                    </h1>
                    <p className="mt-1 text-sm text-neutral-500 dark:text-neutral-400">
                        Sign in to manage articles, media and publishing.
                    </p>
                </div>

                <Form action="/cp/login" method="post" className="space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label
                                    htmlFor="email"
                                    className="mb-1.5 block text-sm font-semibold text-neutral-800 dark:text-neutral-200"
                                >
                                    Email address
                                </label>
                                <input
                                    id="email"
                                    type="email"
                                    name="email"
                                    required
                                    autoFocus
                                    placeholder="admin@kalochokh.com"
                                    className="w-full rounded-xl border border-neutral-300 bg-white px-3.5 py-2.5 text-sm focus:border-[#E10600] focus:outline-none dark:border-neutral-700 dark:bg-neutral-900 dark:text-white"
                                />
                                {errors.email && <p className="mt-1 text-xs text-[#E10600]">{errors.email}</p>}
                            </div>

                            <div>
                                <label
                                    htmlFor="password"
                                    className="mb-1.5 block text-sm font-semibold text-neutral-800 dark:text-neutral-200"
                                >
                                    Password
                                </label>
                                <input
                                    id="password"
                                    type="password"
                                    name="password"
                                    required
                                    placeholder="••••••••"
                                    className="w-full rounded-xl border border-neutral-300 bg-white px-3.5 py-2.5 text-sm focus:border-[#E10600] focus:outline-none dark:border-neutral-700 dark:bg-neutral-900 dark:text-white"
                                />
                                {errors.password && <p className="mt-1 text-xs text-[#E10600]">{errors.password}</p>}
                            </div>

                            <label className="flex items-center gap-2 text-xs font-medium text-neutral-600 dark:text-neutral-400">
                                <input
                                    type="checkbox"
                                    name="remember"
                                    value="1"
                                    className="rounded border-neutral-300 text-[#E10600] focus:ring-[#E10600]"
                                />
                                <span>Keep me signed in</span>
                            </label>

                            <button
                                type="submit"
                                disabled={processing}
                                className="w-full rounded-xl bg-[#E10600] px-4 py-2.5 text-sm font-bold text-white transition-opacity hover:opacity-95 disabled:opacity-60"
                            >
                                {processing ? 'Signing in…' : 'Sign in'}
                            </button>
                        </>
                    )}
                </Form>

                <div className="mt-6 border-t border-neutral-100 pt-4 text-center dark:border-neutral-800">
                    <Link href="/" className="text-xs font-semibold text-neutral-500 hover:text-[#E10600]">
                        ← Back to website
                    </Link>
                </div>
            </div>
        </div>
    );
}

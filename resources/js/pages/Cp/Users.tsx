import { EditorDialog } from '../../components/EditorDialog';
import { useState } from 'react';
import { Form, router } from '@inertiajs/react';

import { CpLayout, useStaff } from '../../layouts/CpLayout';
import { useDialogs } from '../../components/Dialogs';
import type { StaffUser } from '../../types/news';

export default function Users({ users }: { users: StaffUser[] }) {
    const dialogs = useDialogs();
    const { user: current } = useStaff();
    const updateRole = (user: StaffUser, nextRole: string) => {
        router.put(`/cp/users/${user.id}`, { name: user.name, role: nextRole }, { preserveScroll: true });
    };

    const removeUser = async (user: StaffUser) => {
        if (
            !(await dialogs.confirm({
                title: 'Remove team member?',
                description: `Remove “${user.name}” from the team?`,
                tone: 'danger',
                confirmLabel: 'Remove member',
            }))
        ) {
            return;
        }
        router.delete(`/cp/users/${user.id}`, { preserveScroll: true });
    };

    const [showForm, setShowForm] = useState(false);
    function closeForm() {
        setShowForm(false);
    }
    return (
        <CpLayout
            title="Team and roles"
            actions={
                <button type="button" className="cp-primary" onClick={() => setShowForm(true)}>
                    Add team member
                </button>
            }
        >
            <div>
                {showForm && (
                    <EditorDialog label={'Add team member'} onClose={closeForm}>
                        <h2 className="mb-1 font-display text-lg font-bold">New team member</h2>
                        <p className="mb-4 text-xs text-neutral-500">
                            Reporters write and submit their own articles. Editors manage publishing, the homepage and
                            feeds. Admins also manage the team and site settings.
                        </p>

                        <Form
                            action="/cp/users"
                            method="post"
                            resetOnSuccess
                            onSuccess={closeForm}
                            className="space-y-3.5"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <div>
                                        <label className="mb-1 block text-xs font-semibold">Name *</label>
                                        <input
                                            type="text"
                                            name="name"
                                            required
                                            placeholder="Full name"
                                            className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                        />
                                        {errors.name && <p className="mt-1 text-xs text-[#E10600]">{errors.name}</p>}
                                    </div>

                                    <div>
                                        <label className="mb-1 block text-xs font-semibold">Email *</label>
                                        <input
                                            type="email"
                                            name="email"
                                            required
                                            placeholder="reporter@kalochokh.com"
                                            className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                        />
                                        {errors.email && <p className="mt-1 text-xs text-[#E10600]">{errors.email}</p>}
                                    </div>

                                    <div>
                                        <label className="mb-1 block text-xs font-semibold">
                                            Password (at least 8 characters) *
                                        </label>
                                        <input
                                            type="password"
                                            name="password"
                                            required
                                            className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                        />
                                        {errors.password && (
                                            <p className="mt-1 text-xs text-[#E10600]">{errors.password}</p>
                                        )}
                                    </div>

                                    <div>
                                        <label className="mb-1 block text-xs font-semibold">Role</label>
                                        <select
                                            name="role"
                                            defaultValue="editor"
                                            className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                        >
                                            <option value="admin">Admin</option>
                                            <option value="editor">Editor</option>
                                            <option value="reporter">Reporter</option>
                                        </select>
                                    </div>

                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="w-full rounded-xl bg-[#E10600] py-2.5 text-sm font-bold text-white hover:opacity-90"
                                    >
                                        {processing ? 'Adding…' : 'Add team member'}
                                    </button>
                                </>
                            )}
                        </Form>
                    </EditorDialog>
                )}
                <section className="rounded-2xl border border-neutral-200 bg-white p-5 dark:border-neutral-800 dark:bg-[#14161D]">
                    <h2 className="mb-4 font-display text-lg font-bold">Team members</h2>
                    <div className="divide-y divide-neutral-100 dark:divide-neutral-800">
                        {users.map((member) => (
                            <div
                                key={member.id}
                                className="flex flex-col gap-3 py-3.5 first:pt-0 last:pb-0 sm:flex-row sm:items-center sm:justify-between"
                            >
                                <div>
                                    <p className="font-display text-base font-bold">{member.name}</p>
                                    <p className="text-xs text-neutral-500">{member.email}</p>
                                </div>
                                <div className="flex items-center gap-2">
                                    <select
                                        disabled={current?.id === member.id}
                                        value={member.role}
                                        onChange={(e) => updateRole(member, e.target.value)}
                                        className="rounded-lg border border-neutral-300 bg-white px-2.5 py-1.5 text-xs font-semibold dark:border-neutral-700 dark:bg-neutral-900"
                                    >
                                        <option value="admin">Admin</option>
                                        <option value="editor">Editor</option>
                                        <option value="reporter">Reporter</option>
                                        <option value="reader">Reader</option>
                                    </select>
                                    <button
                                        type="button"
                                        hidden={current?.id === member.id}
                                        onClick={() => removeUser(member)}
                                        className="rounded-lg px-2.5 py-1.5 text-xs font-semibold text-red-600 hover:bg-red-50 dark:hover:bg-red-950/40"
                                    >
                                        Delete
                                    </button>
                                </div>
                            </div>
                        ))}
                    </div>
                </section>
            </div>
        </CpLayout>
    );
}

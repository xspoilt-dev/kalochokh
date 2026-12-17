import { EditorDialog } from '../../components/EditorDialog';

import { Form, router } from '@inertiajs/react';
import { useState } from 'react';

import { CpLayout } from '../../layouts/CpLayout';
import { useDialogs } from '../../components/Dialogs';
import type { Category } from '../../types/news';

export default function Categories({ categories }: { categories: Category[] }) {
    const dialogs = useDialogs();
    const [editing, setEditing] = useState<Category | null>(null);

    const toggleActive = (cat: Category) => {
        router.put(
            `/cp/categories/${cat.id}`,
            {
                name_bn: cat.name_bn,
                slug: cat.slug,
                description: cat.description,
                color: cat.color,
                sort_order: cat.sort_order,
                is_active: !cat.is_active,
            },
            { preserveScroll: true },
        );
    };

    const removeCategory = async (cat: Category) => {
        if (
            !(await dialogs.confirm({
                title: 'Delete category?',
                description: `Delete “${cat.name_bn}”? Check its associated articles first.`,
                tone: 'danger',
                confirmLabel: 'Delete category',
            }))
        ) {
            return;
        }
        router.delete(`/cp/categories/${cat.id}`, { preserveScroll: true });
    };

    const [showForm, setShowForm] = useState(false);
    function closeForm() {
        setShowForm(false);
        setEditing(null);
    }
    return (
        <CpLayout
            title="Categories"
            actions={
                <button type="button" className="cp-primary" onClick={() => setShowForm(true)}>
                    Add category
                </button>
            }
        >
            <div>
                {showForm && (
                    <EditorDialog label={editing ? 'Edit category' : 'Add category'} onClose={closeForm}>
                        <h2 className="mb-4 font-display text-lg font-bold">
                            {editing ? 'Edit category' : 'New category'}
                        </h2>{' '}
                        <Form
                            key={editing?.id ?? 'new'}
                            action={editing ? `/cp/categories/${editing.id}` : '/cp/categories'}
                            method={editing ? 'put' : 'post'}
                            resetOnSuccess={!editing}
                            onSuccess={closeForm}
                            className="space-y-3.5"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <div>
                                        <label className="mb-1 block text-xs font-semibold">
                                            Category name in Bangla *
                                        </label>
                                        <input
                                            type="text"
                                            name="name_bn"
                                            required
                                            defaultValue={editing?.name_bn ?? ''}
                                            placeholder="Enter the category name"
                                            className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                        />
                                        {errors.name_bn && (
                                            <p className="mt-1 text-xs text-[#E10600]">{errors.name_bn}</p>
                                        )}
                                    </div>

                                    <div>
                                        <label className="mb-1 block text-xs font-semibold">URL slug</label>
                                        <input
                                            type="text"
                                            name="slug"
                                            defaultValue={editing?.slug ?? ''}
                                            placeholder="education"
                                            className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                        />
                                    </div>

                                    <div>
                                        <label className="mb-1 block text-xs font-semibold">Description</label>
                                        <input
                                            type="text"
                                            name="description"
                                            defaultValue={editing?.description ?? ''}
                                            placeholder="Describe this section for readers"
                                            className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                        />
                                    </div>

                                    <div className="grid grid-cols-2 gap-3">
                                        <div>
                                            <label className="mb-1 block text-xs font-semibold">Color</label>
                                            <input
                                                type="color"
                                                name="color"
                                                defaultValue={editing?.color ?? '#E10600'}
                                                className="h-10 w-full cursor-pointer rounded-xl border border-neutral-300 bg-white p-1 dark:border-neutral-700 dark:bg-neutral-900"
                                            />
                                        </div>
                                        <div>
                                            <label className="mb-1 block text-xs font-semibold">Display order</label>
                                            <input
                                                type="number"
                                                name="sort_order"
                                                defaultValue={editing?.sort_order ?? categories.length + 1}
                                                className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                            />
                                        </div>
                                    </div>

                                    <label className="flex items-center gap-2 text-xs font-medium">
                                        <input
                                            type="checkbox"
                                            name="is_active"
                                            value="1"
                                            defaultChecked={editing ? editing.is_active : true}
                                            className="rounded border-neutral-300 text-[#E10600]"
                                        />
                                        <span>Show in navigation</span>
                                    </label>

                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="w-full rounded-xl bg-[#E10600] py-2.5 text-sm font-bold text-white hover:opacity-90"
                                    >
                                        {processing ? 'Saving…' : editing ? 'Save changes' : 'Add category'}
                                    </button>
                                </>
                            )}
                        </Form>
                    </EditorDialog>
                )}
                <section className="rounded-2xl border border-neutral-200 bg-white p-5 dark:border-neutral-800 dark:bg-[#14161D]">
                    <h2 className="mb-4 font-display text-lg font-bold">All categories</h2>
                    <div className="divide-y divide-neutral-100 dark:divide-neutral-800">
                        {categories.map((cat) => (
                            <div
                                key={cat.id}
                                className="flex flex-col gap-3 py-3.5 first:pt-0 last:pb-0 sm:flex-row sm:items-center sm:justify-between"
                            >
                                <div className="flex items-center gap-3">
                                    <span
                                        className="h-4 w-4 shrink-0 rounded-full"
                                        style={{ backgroundColor: cat.color || '#E10600' }}
                                    />
                                    <div>
                                        <div className="flex items-center gap-2">
                                            <h3 className="font-display text-base font-bold">{cat.name_bn}</h3>
                                            <span className="rounded bg-neutral-100 px-2 py-0.5 text-[11px] text-neutral-600 dark:bg-neutral-800 dark:text-neutral-300">
                                                /{cat.slug}
                                            </span>
                                            {typeof cat.articles_count === 'number' && (
                                                <span className="text-xs text-neutral-400">
                                                    ({cat.articles_count}{' '}
                                                    {cat.articles_count === 1 ? 'article' : 'articles'})
                                                </span>
                                            )}
                                        </div>
                                        {cat.description && (
                                            <p className="mt-0.5 text-xs text-neutral-500">{cat.description}</p>
                                        )}
                                    </div>
                                </div>

                                <div className="flex items-center gap-2 text-xs font-semibold">
                                    <button
                                        type="button"
                                        onClick={() => {
                                            setEditing(cat);
                                            setShowForm(true);
                                        }}
                                        className="rounded-lg border border-neutral-200 px-3 py-1.5 hover:border-[#E10600] dark:border-neutral-700"
                                    >
                                        Edit
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => toggleActive(cat)}
                                        className={`rounded-lg px-3 py-1.5 ${
                                            cat.is_active
                                                ? 'bg-emerald-100 text-emerald-800'
                                                : 'bg-neutral-100 text-neutral-600'
                                        }`}
                                    >
                                        {cat.is_active ? 'Active' : 'Inactive'}
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => removeCategory(cat)}
                                        className="rounded-lg px-2 py-1.5 text-red-600 hover:bg-red-50 dark:hover:bg-red-950/40"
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

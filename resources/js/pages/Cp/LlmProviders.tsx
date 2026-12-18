import { EditorDialog } from '../../components/EditorDialog';

import { router, useForm } from '@inertiajs/react';
import { useState, type FormEvent } from 'react';

import { CpLayout } from '../../layouts/CpLayout';
import { useDialogs } from '../../components/Dialogs';

type Provider = {
    id: number;
    name: string;
    base_url: string;
    model: string;
    reasoning_enabled: boolean;
    reasoning_effort: string;
    json_mode: boolean;
    max_tokens: number;
    is_active: boolean;
};

const field =
    'mt-1 block w-full rounded-lg border border-neutral-300 bg-transparent p-2.5 text-sm dark:border-neutral-700';

function ProviderForm({ provider, close }: { provider: Provider | null; close: () => void }) {
    const form = useForm({
        name: provider?.name ?? '',
        base_url: provider?.base_url ?? 'https://api.openai.com/v1',
        api_key: '',
        model: provider?.model ?? '',
        reasoning_enabled: provider?.reasoning_enabled ?? false,
        reasoning_effort: provider?.reasoning_effort ?? 'medium',
        json_mode: provider?.json_mode ?? false,
        max_tokens: provider?.max_tokens ?? 4096,
        is_active: provider?.is_active ?? true,
    });
    function submit(event: FormEvent) {
        event.preventDefault();
        const options = {
            onSuccess: () => {
                form.reset('api_key');
                close();
            },
        };
        if (provider) form.put('/cp/llm-providers/' + provider.id, options);
        else form.post('/cp/llm-providers', options);
    }
    return (
        <form onSubmit={submit} className="space-y-4">
            <h2 className="text-lg font-bold">{provider ? 'Edit provider' : 'Add provider'}</h2>
            {!provider && (
                <div className="flex flex-wrap gap-2">
                    {['OpenRouter', 'OpenAI'].map((name) => (
                        <button
                            type="button"
                            key={name}
                            className="cp-btn"
                            onClick={() =>
                                form.setData((data) => ({
                                    ...data,
                                    name,
                                    base_url:
                                        name === 'OpenRouter'
                                            ? 'https://openrouter.ai/api/v1'
                                            : 'https://api.openai.com/v1',
                                    api_key: '',
                                    model: '',
                                    json_mode: false,
                                    reasoning_enabled: false,
                                }))
                            }
                        >
                            Use {name}
                        </button>
                    ))}
                </div>
            )}
            <label className="block text-sm font-semibold">
                Display name
                <input
                    className={field}
                    required
                    value={form.data.name}
                    onChange={(e) => form.setData('name', e.target.value)}
                />
            </label>
            <label className="block text-sm font-semibold">
                API base URL
                <input
                    className={field}
                    type="url"
                    required
                    value={form.data.base_url}
                    onChange={(e) => form.setData('base_url', e.target.value)}
                />
                <span className="text-xs font-normal text-neutral-500">
                    OpenRouter uses https://openrouter.ai/api/v1
                </span>
            </label>
            <label className="block text-sm font-semibold">
                API key
                <input
                    className={field}
                    type="password"
                    autoComplete="new-password"
                    required={!provider}
                    placeholder={provider ? 'Leave blank to keep the saved key' : 'Enter API key'}
                    value={form.data.api_key}
                    onChange={(e) => form.setData('api_key', e.target.value)}
                />
            </label>
            <label className="block text-sm font-semibold">
                Model name
                <input
                    className={field}
                    required
                    value={form.data.model}
                    placeholder={
                        form.data.base_url.includes('openrouter.ai')
                            ? 'publisher/model-id'
                            : 'Model ID from your provider'
                    }
                    onChange={(e) => form.setData('model', e.target.value)}
                />
            </label>
            <label className="block text-sm font-semibold">
                Maximum output tokens per request
                <input
                    className={field}
                    type="number"
                    min={1}
                    max={32768}
                    required
                    value={form.data.max_tokens}
                    onChange={(e) => form.setData('max_tokens', Number(e.target.value))}
                />
                <span className="mt-1 block text-xs font-normal text-neutral-500">
                    Try 4,096 for Bangla articles. Reasoning can consume part of this budget.
                </span>
            </label>
            <div className="flex flex-wrap gap-2">
                {[1024, 4096, 8192].map((n) => (
                    <button
                        type="button"
                        key={n}
                        className="cp-btn"
                        aria-pressed={form.data.max_tokens === n}
                        onClick={() => form.setData('max_tokens', n)}
                    >
                        {n} tokens
                    </button>
                ))}
            </div>
            <label className="flex items-center gap-2 text-sm">
                <input
                    type="checkbox"
                    checked={form.data.reasoning_enabled}
                    onChange={(e) => form.setData('reasoning_enabled', e.target.checked)}
                />{' '}
                Enable reasoning
            </label>
            {form.data.reasoning_enabled && (
                <label className="block text-sm font-semibold">
                    Reasoning effort
                    <select
                        className={field}
                        value={form.data.reasoning_effort}
                        onChange={(e) => form.setData('reasoning_effort', e.target.value)}
                    >
                        <option value="low">Low</option>
                        <option value="medium">Medium</option>
                        <option value="high">High</option>
                    </select>
                </label>
            )}
            <label className="flex items-center gap-2 text-sm">
                <input
                    type="checkbox"
                    checked={form.data.json_mode}
                    onChange={(e) => form.setData('json_mode', e.target.checked)}
                />{' '}
                Request JSON responses
            </label>
            <label className="flex items-center gap-2 text-sm">
                <input
                    type="checkbox"
                    checked={form.data.is_active}
                    onChange={(e) => form.setData('is_active', e.target.checked)}
                />{' '}
                Provider enabled
            </label>
            <p className="text-xs text-neutral-500">
                Enable reasoning and JSON only when supported by your model. If OpenRouter rejects a reasoning or JSON
                option, the app can retry once using the model default. Required reasoning can consume output tokens.
            </p>
            {Object.entries(form.errors).map(([key, message]) => (
                <p role="alert" key={key} className="text-sm text-red-600">
                    {message}
                </p>
            ))}
            <div className="flex gap-3">
                <button className="cp-primary" disabled={form.processing} type="submit">
                    Save provider
                </button>
                {provider && (
                    <button type="button" onClick={close} className="rounded-lg border px-3">
                        Cancel
                    </button>
                )}
            </div>
        </form>
    );
}

export default function LlmProviders({ providers }: { providers: Provider[] }) {
    const dialogs = useDialogs();
    const [editing, setEditing] = useState<Provider | null>(null);
    const [showForm, setShowForm] = useState(false);
    function closeForm() {
        setShowForm(false);
        setEditing(null);
    }
    return (
        <CpLayout
            title="AI providers"
            actions={
                <button type="button" className="cp-primary" onClick={() => setShowForm(true)}>
                    Add provider
                </button>
            }
        >
            <div>
                {showForm && (
                    <EditorDialog label={editing ? 'Edit provider' : 'Add provider'} onClose={closeForm}>
                        <ProviderForm key={editing?.id ?? 'new'} provider={editing} close={closeForm} />
                    </EditorDialog>
                )}
                <section className="rounded-xl border border-neutral-200 bg-white p-5 dark:border-neutral-800 dark:bg-[#14161D]">
                    <h2 className="mb-4 text-lg font-bold">Configured providers</h2>
                    {!providers.length && <p className="text-sm text-neutral-500">No providers configured yet.</p>}
                    <div className="divide-y divide-neutral-200 dark:divide-neutral-800">
                        {providers.map((provider) => (
                            <div className="space-y-2 py-4" key={provider.id}>
                                <h3 className="font-bold">
                                    {provider.name}{' '}
                                    <span className="text-xs font-normal text-neutral-500">
                                        {provider.is_active ? 'Enabled' : 'Disabled'}
                                    </span>
                                </h3>
                                <p className="break-all text-sm text-neutral-500">
                                    {provider.base_url} · {provider.model}
                                </p>
                                <div className="flex flex-wrap gap-3 text-sm font-semibold">
                                    <button
                                        type="button"
                                        className="underline"
                                        onClick={() => {
                                            setEditing(provider);
                                            setShowForm(true);
                                        }}
                                    >
                                        Edit
                                    </button>
                                    <button
                                        type="button"
                                        disabled={!provider.is_active}
                                        className="underline disabled:opacity-40"
                                        onClick={async () => {
                                            if (
                                                await dialogs.confirm({
                                                    title: 'Test connection?',
                                                    description:
                                                        'A small request will be sent to your provider. Token charges may apply.',
                                                    confirmLabel: 'Test connection',
                                                })
                                            )
                                                router.post('/cp/llm-providers/' + provider.id + '/test');
                                        }}
                                    >
                                        Test connection
                                    </button>
                                    <button
                                        type="button"
                                        className="text-red-600"
                                        onClick={async () => {
                                            if (
                                                await dialogs.confirm({
                                                    title: 'Delete provider?',
                                                    description: `Remove “${provider.name}” and its saved API key?`,
                                                    tone: 'danger',
                                                    confirmLabel: 'Delete provider',
                                                })
                                            )
                                                router.delete('/cp/llm-providers/' + provider.id, {
                                                    onSuccess: () => setEditing(null),
                                                });
                                        }}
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

import { Link } from '@inertiajs/react';
import type { Editor } from '@tiptap/react';
import { MessageSquareText, Send } from 'lucide-react';
import { useState } from 'react';

const fields = {
    body: 'Article body',
    selection: 'Selected text',
    title: 'Headline',
    subtitle: 'Subtitle',
    summary: 'Summary',
    tags: 'Tags',
    meta_title: 'SEO title',
    meta_description: 'SEO description',
    cover_caption: 'Cover caption',
    social_caption: 'Social caption',
};
type Field = keyof typeof fields;
type Target = Exclude<Field, 'selection'>;
type ArticleText = Record<Target, string> & { is_ai_assisted: boolean; source_name: string };
type Turn = {
    question: string;
    reply: string;
    replacement?: string | null;
    field: Field;
    original: string;
    from: number;
    to: number;
};
type Props = {
    editor: Editor;
    providers: { id: number; name: string }[];
    admin: boolean;
    provider: string;
    setProvider: (value: string) => void;
    rewriting: boolean;
    onRewrite?: () => Promise<void>;
    article: ArticleText;
    onApply: (field: Target, text: string, assisted: boolean) => void;
};

export function ArticleAssistant({
    editor,
    providers,
    article,
    onApply,
    admin,
    provider,
    setProvider,
    rewriting,
    onRewrite,
}: Props) {
    const [field, setField] = useState<Field>('body');
    const [question, setQuestion] = useState('');
    const [turns, setTurns] = useState<Turn[]>([]);
    const [sending, setBusy] = useState(false);
    const busy = sending || rewriting;
    const [error, setError] = useState('');
    const [undo, setUndo] = useState<{ key: Target; before: string; after: string; assisted: boolean } | null>(null);
    const [pending, setPending] = useState(false);
    const latest = turns.at(-1);
    const key: Target = field === 'selection' ? 'body' : field;
    const chosen = provider || (providers.length === 1 ? String(providers[0].id) : '');
    const stale = latest && article[key] !== latest.original;

    function reset() {
        setTurns([]);
        setPending(false);
        setError('');
    }
    async function ask() {
        if (!chosen || busy || !question.trim()) return;
        if (field === 'body' && onRewrite && /^(write|rewrite|লিখুন|পুনর্লিখুন)[.!।]?$/i.test(question.trim())) {
            reset();
            await onRewrite();
            return;
        }
        const { from, to, $from, $to } = editor.state.selection;
        const body = editor.getText();
        const text =
            field === 'selection'
                ? editor.state.doc.textBetween(from, to, '\n')
                : field === 'body'
                  ? body
                  : article[field];
        if (
            field === 'selection' &&
            (!text.trim() ||
                !$from.sameParent($to) ||
                editor.state.doc.slice(from, to).content.content.some((node) => !node.isText))
        ) {
            setError('Highlight text within one paragraph in the visual editor first.');
            return;
        }
        if (Array.from(text).length > 20000) {
            setError('This field exceeds 20,000 characters. Select a shorter passage instead.');
            return;
        }
        const request = { question: question.trim(), original: article[key], field, from, to };
        const context = [
            article.source_name,
            field === 'title' ? '' : article.title,
            field === 'summary' ? '' : article.summary,
            field === 'body' || field === 'selection' ? '' : body,
        ]
            .filter(Boolean)
            .join('\n')
            .slice(0, 10000);
        const previous = latest ? [latest.question, latest.reply].filter(Boolean).join('\n').slice(0, 2000) : null;
        setBusy(true);
        setError('');
        try {
            const token = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/)?.[1];
            const response = await fetch('/cp/article-assistant', {
                method: 'POST',
                headers: {
                    Accept: 'application/json',
                    'Content-Type': 'application/json',
                    'X-XSRF-TOKEN': token ? decodeURIComponent(token) : '',
                },
                body: JSON.stringify({
                    provider_id: Number(chosen),
                    field,
                    instruction: request.question,
                    text,
                    context,
                    previous,
                }),
            });
            if (!response.ok) throw new Error('Request failed. Check your session and input length.');
            const data = await response.json();
            if (!data.reply) throw new Error(data.error || 'No suggestion returned.');
            setTurns((old) => [...old.slice(-3), { ...request, reply: data.reply, replacement: data.replacement }]);
            setPending(Boolean(data.replacement && data.replacement !== text));
            setQuestion('');
        } catch (e) {
            setError(e instanceof Error ? e.message : 'Could not reach the assistant.');
        } finally {
            setBusy(false);
        }
    }
    function apply() {
        if (!latest?.replacement || stale || latest.field !== field || busy) return;
        let next = latest.replacement;
        if (field === 'selection') {
            const transaction = editor.state.tr.insertText(next, latest.from, latest.to);
            editor.view.dispatch(transaction);
            editor.commands.setTextSelection({ from: latest.from, to: latest.from + next.length });
            next = editor.getHTML();
        } else if (field === 'body') {
            const paragraphs = next
                .split(/\n\s*\n/)
                .filter((p) => p.trim())
                .map((text) => ({ type: 'paragraph', content: [{ type: 'text', text }] }));
            editor.commands.setContent({ type: 'doc', content: paragraphs }, { emitUpdate: false });
            next = editor.getHTML();
        }
        setUndo({ key, before: article[key], after: next, assisted: article.is_ai_assisted });
        onApply(key, next, true);
        setPending(false);
    }
    const button = 'text-sm font-semibold text-red-700 disabled:opacity-50 dark:text-red-400';
    return (
        <details className="border-b border-neutral-200 px-4 py-3 dark:border-neutral-700">
            <summary className="cursor-pointer text-sm font-semibold">
                <MessageSquareText className="mx-2 inline" size={16} />
                AI editor chat
            </summary>
            {!providers.length ? (
                <p className="mt-3 text-sm">
                    No active AI provider.{' '}
                    {admin ? (
                        <Link className={button} href="/cp/llm-providers" target="_blank" rel="noopener noreferrer">
                            Configure a provider
                        </Link>
                    ) : (
                        'Ask an administrator to enable one.'
                    )}
                </p>
            ) : (
                <div className="mt-3 grid gap-3">
                    <div className="grid gap-2 sm:grid-cols-2">
                        <select
                            aria-label="Chat provider"
                            className="cp-input min-w-0"
                            disabled={busy}
                            value={chosen}
                            onChange={(event) => {
                                reset();
                                setProvider(event.target.value);
                            }}
                        >
                            {providers.map((p) => (
                                <option key={p.id} value={p.id}>
                                    {p.name}
                                </option>
                            ))}
                        </select>
                        <select
                            aria-label="Edit target"
                            className="cp-input"
                            disabled={busy}
                            value={field}
                            onChange={(event) => {
                                reset();
                                setField(event.target.value as Field);
                            }}
                        >
                            {Object.entries(fields).map(([name, label]) => (
                                <option key={name} value={name}>
                                    {label}
                                </option>
                            ))}
                        </select>
                    </div>
                    {field === 'selection' && (
                        <p className="text-sm">Highlight text in one paragraph below before sending.</p>
                    )}
                    {turns.length > 0 && (
                        <div role="log" className="grid gap-2 text-sm">
                            {turns.slice(0, -1).map((turn, i) => (
                                <details key={i}>
                                    <summary className="cursor-pointer truncate">{turn.question}</summary>
                                    <p>{turn.reply}</p>
                                </details>
                            ))}
                            <p className="justify-self-end rounded-lg bg-neutral-100 px-3 py-2 dark:bg-neutral-800">
                                {latest?.question}
                            </p>
                            <p className="whitespace-pre-wrap">{latest?.reply}</p>
                            {pending && (
                                <div className="grid gap-2 rounded-lg border border-neutral-200 p-3 dark:border-neutral-700">
                                    <strong>Suggested {fields[field].toLowerCase()}</strong>
                                    <p className="max-h-56 overflow-y-auto whitespace-pre-wrap">
                                        {latest?.replacement}
                                    </p>
                                    {field === 'body' && (
                                        <p className="text-xs">
                                            Replaces the whole body with plain paragraphs, including any links,
                                            formatting and images. Choose Selected text for a smaller edit.
                                        </p>
                                    )}
                                    {stale && (
                                        <p role="alert">Your text changed. Ask again to update this suggestion.</p>
                                    )}
                                    <div className="flex gap-4">
                                        <button
                                            type="button"
                                            className="cp-primary"
                                            disabled={busy || stale}
                                            onClick={apply}
                                        >
                                            Apply to draft
                                        </button>
                                        <button type="button" disabled={busy} onClick={() => setPending(false)}>
                                            Dismiss
                                        </button>
                                    </div>
                                </div>
                            )}
                        </div>
                    )}
                    {undo && article[undo.key] === undo.after && (
                        <div role="status" className="flex items-center gap-3 text-sm">
                            Applied to {fields[undo.key].toLowerCase()}.
                            <button
                                className={button}
                                type="button"
                                disabled={busy}
                                onClick={() => {
                                    onApply(undo.key, undo.before, undo.assisted);
                                    setUndo(null);
                                }}
                            >
                                Undo
                            </button>
                        </div>
                    )}
                    <textarea
                        aria-label="Message the editor"
                        className="cp-input w-full"
                        rows={2}
                        maxLength={2000}
                        disabled={busy}
                        placeholder="Fix spelling, shorten the lead or flag unsupported claims…"
                        value={question}
                        onChange={(e) => setQuestion(e.target.value)}
                        onKeyDown={(e) => {
                            if (e.key === 'Enter' && (e.ctrlKey || e.metaKey) && !e.nativeEvent.isComposing) {
                                e.preventDefault();
                                void ask();
                            }
                        }}
                    />
                    {error && (
                        <p className="text-sm text-red-600" role="alert">
                            {error}
                        </p>
                    )}
                    <div className="flex flex-wrap items-center gap-3">
                        <button
                            type="button"
                            className="cp-primary"
                            disabled={!chosen || busy || !question.trim()}
                            onClick={() => void ask()}
                        >
                            <Send size={15} />
                            {busy ? 'Thinking…' : 'Send'}
                        </button>
                        {turns.length > 0 && (
                            <button type="button" className="text-sm underline" disabled={busy} onClick={reset}>
                                Clear chat
                            </button>
                        )}
                        <p className="min-w-40 flex-1 text-xs text-neutral-500">
                            {field === 'body' && onRewrite && '“Write” runs Rewrite & fill SEO. '}Sends draft text and
                            recent chat context. Token charges may apply. Verify before saving.
                        </p>
                    </div>
                </div>
            )}
        </details>
    );
}

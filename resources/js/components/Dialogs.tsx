import { AlertTriangle, CircleHelp, X } from 'lucide-react';
import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from 'react';

type DialogOptions = {
    title: string;
    description?: string;
    confirmLabel?: string;
    tone?: 'danger' | 'default';
    requiredText?: string;
};

type PromptOptions = DialogOptions & {
    label: string;
    initialValue?: string;
    placeholder?: string;
    validate?: (value: string) => string | undefined;
};

type Request = { options: DialogOptions | PromptOptions; prompt: boolean };
type Dialogs = {
    confirm: (options: DialogOptions) => Promise<boolean>;
    prompt: (options: PromptOptions) => Promise<string | null>;
};

const DialogContext = createContext<Dialogs | null>(null);

export function useDialogs(): Dialogs {
    const dialogs = useContext(DialogContext);
    if (!dialogs) throw new Error('DialogProvider is required.');
    return dialogs;
}

export function DialogProvider({ children }: { children: ReactNode }) {
    const [request, setRequest] = useState<Request | null>(null);
    const resolve = useRef<((value: string | null) => void) | null>(null);
    const open = useCallback(
        (next: Request) =>
            new Promise<string | null>((done) => {
                resolve.current?.(null);
                resolve.current = done;
                setRequest(next);
            }),
        [],
    );
    const close = useCallback((value: string | null) => {
        const done = resolve.current;
        resolve.current = null;
        setRequest(null);
        done?.(value);
    }, []);
    useEffect(
        () => () => {
            resolve.current?.(null);
        },
        [],
    );
    const confirm = useCallback(
        async (options: DialogOptions) => (await open({ options, prompt: false })) !== null,
        [open],
    );
    const prompt = useCallback((options: PromptOptions) => open({ options, prompt: true }), [open]);
    return (
        <DialogContext.Provider value={{ confirm, prompt }}>
            {children}
            {request && <ActionDialog key={request.options.title} request={request} close={close} />}
        </DialogContext.Provider>
    );
}

function ActionDialog({ request, close }: { request: Request; close: (value: string | null) => void }) {
    const dialog = useRef<HTMLDialogElement>(null);
    const input = useRef<HTMLInputElement>(null);
    const cancel = useRef<HTMLButtonElement>(null);
    const options = request.options;
    const prompt = request.prompt ? (options as PromptOptions) : null;
    const [value, setValue] = useState(prompt?.initialValue ?? '');
    const [typed, setTyped] = useState('');
    const [error, setError] = useState('');
    const danger = options.tone === 'danger';
    const Icon = danger ? AlertTriangle : CircleHelp;

    useEffect(() => {
        const element = dialog.current;
        element?.showModal();
        if (prompt) input.current?.focus();
        else cancel.current?.focus();
        return () => {
            element?.close();
        };
    }, [prompt]);

    function submit() {
        if (options.requiredText && typed !== options.requiredText) return;
        const problem = prompt?.validate?.(value);
        if (problem) {
            setError(problem);
            return;
        }
        close(prompt ? value : 'confirmed');
    }

    return (
        <dialog
            ref={dialog}
            aria-labelledby="action-dialog-title"
            aria-describedby={options.description ? 'action-dialog-description' : undefined}
            className="m-auto w-[calc(100%-2rem)] max-w-md rounded-2xl border border-neutral-200 bg-white p-0 text-neutral-900 shadow-2xl backdrop:bg-neutral-950/55 backdrop:backdrop-blur-[2px] dark:border-neutral-700 dark:bg-[#191B22] dark:text-neutral-100"
            onCancel={(event) => {
                event.preventDefault();
                close(null);
            }}
        >
            <form
                onSubmit={(event) => {
                    event.preventDefault();
                    submit();
                }}
            >
                <div className="p-6">
                    <div className="mb-4 flex items-start justify-between gap-4">
                        <span
                            className={
                                'grid size-10 place-items-center rounded-xl ' +
                                (danger
                                    ? 'bg-red-100 text-red-700 dark:bg-red-950 dark:text-red-300'
                                    : 'bg-neutral-100 text-neutral-700 dark:bg-neutral-800 dark:text-neutral-300')
                            }
                        >
                            <Icon size={21} />
                        </span>
                        <button
                            type="button"
                            aria-label="Close dialog"
                            onClick={() => close(null)}
                            className="rounded-lg p-1.5 text-neutral-500 hover:bg-neutral-100 dark:hover:bg-neutral-800"
                        >
                            <X size={18} />
                        </button>
                    </div>
                    <h2 id="action-dialog-title" className="text-xl font-bold tracking-tight">
                        {options.title}
                    </h2>
                    {options.description && (
                        <p
                            id="action-dialog-description"
                            className="mt-2 text-sm leading-relaxed text-neutral-600 dark:text-neutral-400"
                        >
                            {options.description}
                        </p>
                    )}
                    {prompt && (
                        <label className="mt-4 block text-sm font-semibold">
                            {prompt.label}
                            <input
                                ref={input}
                                value={value}
                                placeholder={prompt.placeholder}
                                onChange={(event) => {
                                    setValue(event.target.value);
                                    setError('');
                                }}
                                className="mt-1.5 block w-full rounded-lg border border-neutral-300 bg-transparent px-3 py-2.5 text-sm focus:border-red-600 focus:outline-none dark:border-neutral-700"
                            />
                        </label>
                    )}
                    {options.requiredText && (
                        <label className="mt-4 block text-sm font-semibold">
                            Type {options.requiredText} to confirm
                            <input
                                value={typed}
                                onChange={(event) => setTyped(event.target.value)}
                                autoComplete="off"
                                className="mt-1.5 block w-full rounded-lg border border-neutral-300 bg-transparent px-3 py-2.5 text-sm focus:border-red-600 focus:outline-none dark:border-neutral-700"
                            />
                        </label>
                    )}
                    {error && (
                        <p role="alert" className="mt-2 text-sm text-red-600">
                            {error}
                        </p>
                    )}
                </div>
                <div className="flex justify-end gap-2 border-t border-neutral-200 bg-neutral-50 px-6 py-4 dark:border-neutral-700 dark:bg-neutral-900/40">
                    <button ref={cancel} type="button" className="cp-btn" onClick={() => close(null)}>
                        Cancel
                    </button>
                    <button
                        type="submit"
                        disabled={Boolean(options.requiredText && typed !== options.requiredText)}
                        className={
                            'rounded-lg px-4 py-2 text-sm font-semibold text-white disabled:cursor-not-allowed disabled:opacity-45 ' +
                            (danger ? 'bg-red-700 hover:bg-red-800' : 'bg-[#E10600] hover:bg-red-700')
                        }
                    >
                        {options.confirmLabel ?? 'Confirm'}
                    </button>
                </div>
            </form>
        </dialog>
    );
}

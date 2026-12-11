import { defaultKeymap, history, historyKeymap } from '@codemirror/commands';
import { markdown } from '@codemirror/lang-markdown';
import { HighlightStyle, syntaxHighlighting } from '@codemirror/language';
import { EditorState } from '@codemirror/state';
import { EditorView, keymap, placeholder } from '@codemirror/view';
import { tags } from '@lezer/highlight';
import { marked } from 'marked';
import { useEffect, useRef, useState } from 'react';

type Mode = 'write' | 'preview' | 'split';
type SaveStatus = 'saved' | 'saving' | 'dirty' | 'error';

const theme = EditorView.theme({
    '&': {
        fontSize: '16px',
        fontFamily: 'var(--font-serif)',
        color: 'var(--ink)',
        backgroundColor: 'transparent',
    },
    '&.cm-focused': { outline: 'none' },
    '.cm-content': { padding: '0', lineHeight: '1.7', caretColor: 'var(--navy)' },
    '.cm-line': { padding: '0' },
    '.cm-scroller': { fontFamily: 'inherit' },
    '.cm-cursor': { borderLeftColor: 'var(--navy)' },
    '.cm-placeholder': { color: 'color-mix(in srgb, var(--ink) 40%, transparent)', fontStyle: 'italic' },
    '.cm-selectionBackground, ::selection': { backgroundColor: 'color-mix(in srgb, var(--cyan) 40%, transparent)' },
});

const highlight = HighlightStyle.define([
    { tag: tags.heading1, fontSize: '26px', fontWeight: '600', color: 'var(--navy)', fontFamily: 'var(--font-serif)' },
    { tag: tags.heading2, fontSize: '21px', fontWeight: '600', color: 'var(--navy)' },
    { tag: tags.heading3, fontSize: '18px', fontWeight: '600', color: 'var(--navy)' },
    { tag: tags.strong, fontWeight: '600' },
    { tag: tags.emphasis, fontStyle: 'italic' },
    { tag: tags.link, color: 'var(--blue)', textDecoration: 'underline' },
    { tag: tags.monospace, fontFamily: 'var(--font-mono)', fontSize: '13px', backgroundColor: 'color-mix(in srgb, var(--navy) 10%, transparent)' },
    { tag: tags.quote, color: 'var(--navy)', fontStyle: 'italic' },
]);

export default function NoteEditor({ noteId, initialContent }: { noteId: number; initialContent: string }) {
    const host = useRef<HTMLDivElement | null>(null);
    const view = useRef<EditorView | null>(null);
    const timer = useRef<number | null>(null);
    const [content, setContent] = useState(initialContent);
    const [status, setStatus] = useState<SaveStatus>('saved');
    const [mode, setMode] = useState<Mode>('write');

    const save = async (text: string) => {
        setStatus('saving');
        try {
            const response = await fetch('/api/notes/' + noteId, {
                method: 'PATCH',
                headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
                body: JSON.stringify({ content: text }),
            });
            setStatus(response.ok ? 'saved' : 'error');
        } catch {
            setStatus('error');
        }
    };
    const saveRef = useRef(save);
    saveRef.current = save;

    useEffect(() => {
        if (!host.current) return;
        const state = EditorState.create({
            doc: initialContent,
            extensions: [
                history(),
                keymap.of([...defaultKeymap, ...historyKeymap]),
                markdown(),
                EditorView.lineWrapping,
                placeholder('Start writing...'),
                theme,
                syntaxHighlighting(highlight),
                EditorView.updateListener.of((update) => {
                    if (!update.docChanged) return;
                    const text = update.state.doc.toString();
                    setContent(text);
                    setStatus('dirty');
                    if (timer.current) window.clearTimeout(timer.current);
                    timer.current = window.setTimeout(() => void saveRef.current(text), 800);
                }),
            ],
        });
        const instance = new EditorView({ state, parent: host.current });
        view.current = instance;
        return () => {
            if (timer.current) window.clearTimeout(timer.current);
            instance.destroy();
            view.current = null;
        };
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    useEffect(() => {
        const handler = (event: KeyboardEvent) => {
            if ((event.ctrlKey || event.metaKey) && event.key === 's') {
                event.preventDefault();
                if (view.current) void saveRef.current(view.current.state.doc.toString());
            }
        };
        window.addEventListener('keydown', handler);
        return () => window.removeEventListener('keydown', handler);
    }, []);

    const labels: Record<SaveStatus, string> = {
        saved: 'Saved',
        saving: 'Saving...',
        dirty: 'Unsaved',
        error: 'Save failed',
    };

    return (
        <div data-testid="note-editor">
            <div className="mb-4 flex items-center justify-between border-b border-line pb-2">
                <div className="flex gap-1">
                    {(['write', 'preview', 'split'] as Mode[]).map((item) => (
                        <button
                            key={item}
                            onClick={() => setMode(item)}
                            className={
                                'rounded-[6px] px-2 py-1 text-[12px] capitalize transition-colors ' +
                                (mode === item ? 'bg-navy text-paper' : 'text-ink/60 hover:bg-paper hover:text-navy')
                            }
                        >
                            {item}
                        </button>
                    ))}
                </div>
                <span className={'text-[12px] ' + (status === 'error' ? 'text-red-700' : 'text-ink/50')}>
                    {labels[status]}
                </span>
            </div>

            <div className={mode === 'split' ? 'grid gap-6 md:grid-cols-2' : ''}>
                {mode !== 'preview' ? <div ref={host} className="min-h-[45vh]" /> : null}
                {mode !== 'write' ? (
                    <div
                        className={'prose-note ' + (mode === 'split' ? 'border-line md:border-l md:pl-6' : '')}
                        dangerouslySetInnerHTML={{ __html: marked.parse(content) as string }}
                    />
                ) : null}
            </div>
        </div>
    );
}

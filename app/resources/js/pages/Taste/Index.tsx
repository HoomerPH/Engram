import { Head, router } from '@inertiajs/react';

import AppShell from '../../layouts/app-shell';

interface Preference {
    id: number;
    rule: string;
    scope: string;
    category: string;
    confidence: number;
    evidence: string | null;
    pinned: boolean;
    status: string;
    last_reinforced: string | null;
}

async function act(id: number, action: 'approve' | 'reject' | 'delete', rule?: string) {
    if (rule && !window.confirm('Permanently delete this taste rule?\n"' + rule + '"')) {
        return;
    }
    await fetch('/api/taste/' + id + '/' + action, {
        method: 'POST',
        headers: { Accept: 'application/json' },
    });
    router.reload();
}

const approveClass =
    'rounded-[6px] bg-navy px-2.5 py-1 text-[12px] text-paper transition-opacity hover:opacity-90';
const outlineClass =
    'rounded-[6px] border border-line px-2.5 py-1 text-[12px] text-ink/70 transition-colors hover:border-navy hover:text-navy';

function PreferenceRow({
    preference,
    variant,
}: {
    preference: Preference;
    variant: 'pending' | 'approved' | 'rejected';
}) {
    const testId = variant === 'pending' ? 'taste-pending-row' : variant === 'rejected' ? 'taste-rejected-row' : 'taste-row';
    return (
        <li
            data-testid={testId}
            className={
                'rounded-[10px] border border-line bg-paper/50 p-4' + (variant === 'rejected' ? ' opacity-60' : '')
            }
        >
            <div className="flex items-start justify-between gap-4">
                <div className="min-w-0">
                    <p className="font-serif text-[17px] text-navy">{preference.rule}</p>
                    <p className="mt-1 text-[12px] text-ink/50">
                        {preference.category} · {preference.scope}
                        {preference.pinned ? ' · pinned' : ''}
                        {variant === 'pending' ? ' · pending approval' : ''}
                    </p>
                    {preference.evidence ? (
                        <p className="mt-1 text-[12px] text-ink/50">Evidence: {preference.evidence}</p>
                    ) : null}
                </div>
                <div className="flex shrink-0 flex-col items-end gap-2">
                    <div className="w-28">
                        <div className="h-1.5 overflow-hidden rounded-full bg-line">
                            <div
                                className="h-full rounded-full bg-blue"
                                style={{ width: Math.round(preference.confidence * 100) + '%' }}
                            />
                        </div>
                        <p className="mt-1 text-right font-mono text-[11px] text-ink/50">
                            {preference.confidence.toFixed(2)}
                        </p>
                    </div>
                    <div className="flex gap-2">
                        {variant === 'pending' ? (
                            <button type="button" className={approveClass} onClick={() => void act(preference.id, 'approve')}>
                                Approve
                            </button>
                        ) : null}
                        {variant === 'rejected' ? (
                            <button type="button" className={approveClass} onClick={() => void act(preference.id, 'approve')}>
                                Reinstate
                            </button>
                        ) : null}
                        {variant !== 'rejected' ? (
                            <button type="button" className={outlineClass} onClick={() => void act(preference.id, 'reject')}>
                                Reject
                            </button>
                        ) : null}
                        <button
                            type="button"
                            className={outlineClass}
                            onClick={() => void act(preference.id, 'delete', preference.rule)}
                        >
                            Delete
                        </button>
                    </div>
                </div>
            </div>
        </li>
    );
}

export default function Index({
    pending,
    preferences,
    rejected,
}: {
    pending: Preference[];
    preferences: Preference[];
    rejected: Preference[];
}) {
    return (
        <AppShell>
            <Head title="Taste" />
            <div className="mx-auto max-w-[760px] px-8 py-10">
                <h1 className="font-serif text-[26px] font-medium text-navy">Taste</h1>
                <p className="mt-1 text-[13px] text-ink/50">
                    Preferences learned from your corrections, edits and rejections. Agent-proposed rules wait
                    as pending until you approve them - only approved rules reach agents.
                </p>

                <h2 className="mt-8 font-serif text-[20px] font-medium text-navy">
                    Pending approval ({pending.length})
                </h2>
                {pending.length === 0 ? (
                    <p className="mt-3 text-[13px] text-ink/50">Nothing pending. New agent proposals will wait here.</p>
                ) : (
                    <ul className="mt-3 space-y-3">
                        {pending.map((preference) => (
                            <PreferenceRow key={preference.id} preference={preference} variant="pending" />
                        ))}
                    </ul>
                )}

                <h2 className="mt-10 font-serif text-[20px] font-medium text-navy">Active rules ({preferences.length})</h2>
                {preferences.length === 0 ? (
                    <p className="mt-3 text-[13px] text-ink/50">No approved rules yet.</p>
                ) : (
                    <ul className="mt-3 space-y-3">
                        {preferences.map((preference) => (
                            <PreferenceRow key={preference.id} preference={preference} variant="approved" />
                        ))}
                    </ul>
                )}

                {rejected.length > 0 ? (
                    <>
                        <h2 className="mt-10 font-serif text-[20px] font-medium text-navy">Rejected ({rejected.length})</h2>
                        <ul className="mt-3 space-y-3">
                            {rejected.map((preference) => (
                                <PreferenceRow key={preference.id} preference={preference} variant="rejected" />
                            ))}
                        </ul>
                    </>
                ) : null}
            </div>
        </AppShell>
    );
}

import { Head } from '@inertiajs/react';

import AppShell from '../../layouts/app-shell';

interface Preference {
    id: number;
    rule: string;
    scope: string;
    category: string;
    confidence: number;
    evidence: string | null;
    pinned: boolean;
    last_reinforced: string | null;
}

export default function Index({ preferences }: { preferences: Preference[] }) {
    return (
        <AppShell>
            <Head title="Taste" />
            <div className="mx-auto max-w-[760px] px-8 py-10">
                <h1 className="font-serif text-[26px] font-medium text-navy">Taste</h1>
                <p className="mt-1 text-[13px] text-ink/50">
                    Preferences learned from your corrections, edits and rejections.
                </p>

                {preferences.length === 0 ? (
                    <div className="mt-10 rounded-[10px] border border-dashed border-line p-10 text-center">
                        <p className="font-serif text-[20px] text-navy">No taste learned yet.</p>
                        <p className="mt-1 text-[13px] text-ink/50">
                            Correct the agent a few times and the profile will grow here.
                        </p>
                    </div>
                ) : (
                    <ul className="mt-6 space-y-3">
                        {preferences.map((preference) => (
                            <li key={preference.id} data-testid="taste-row" className="rounded-[10px] border border-line bg-paper/50 p-4">
                                <div className="flex items-start justify-between gap-4">
                                    <div>
                                        <p className="font-serif text-[17px] text-navy">{preference.rule}</p>
                                        <p className="mt-1 text-[12px] text-ink/50">
                                            {preference.category} · {preference.scope}
                                            {preference.pinned ? ' · pinned' : ''}
                                        </p>
                                    </div>
                                    <div className="w-28 shrink-0">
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
                                </div>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </AppShell>
    );
}

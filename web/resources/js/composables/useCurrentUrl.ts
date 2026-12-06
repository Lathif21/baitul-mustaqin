import type { InertiaLinkProps } from '@inertiajs/vue3';
import { usePage } from '@inertiajs/vue3';
import type { ComputedRef, DeepReadonly } from 'vue';
import { computed, readonly } from 'vue';
import { toUrl } from '@/lib/utils';

export type UseCurrentUrlReturn = {
    currentUrl: DeepReadonly<ComputedRef<string>>;
    isCurrentUrl: (
        urlToCheck: NonNullable<InertiaLinkProps['href']>,
        currentUrl?: string,
        startsWith?: boolean,
    ) => boolean;
    isCurrentOrParentUrl: (
        urlToCheck: NonNullable<InertiaLinkProps['href']>,
        currentUrl?: string,
    ) => boolean;
    whenCurrentUrl: <T, F = null>(
        urlToCheck: NonNullable<InertiaLinkProps['href']>,
        ifTrue: T,
        ifFalse?: F,
    ) => T | F;
};

const page = usePage();
const currentUrlReactive = computed(
    () =>
        new URL(
            page.url,
            typeof window !== 'undefined' ? window.location.origin : 'http://localhost',
        ).pathname,
);

type Href = NonNullable<InertiaLinkProps['href']>;

function pathMatches(path: string, urlToCompare: string, startsWith: boolean): boolean {
    return startsWith ? urlToCompare.startsWith(path) : path === urlToCompare;
}

function pathOf(urlString: string): string | undefined {
    if (!urlString.startsWith('http')) {
        return urlString;
    }

    try {
        return new URL(urlString).pathname;
    } catch {
        return undefined;
    }
}

function isCurrentUrl(urlToCheck: Href, currentUrl?: string, startsWith: boolean = false): boolean {
    const path = pathOf(toUrl(urlToCheck));

    return (
        path !== undefined && pathMatches(path, currentUrl ?? currentUrlReactive.value, startsWith)
    );
}

function isCurrentOrParentUrl(urlToCheck: Href, currentUrl?: string): boolean {
    return isCurrentUrl(urlToCheck, currentUrl, true);
}

function whenCurrentUrl<T, F = null>(urlToCheck: Href, ifTrue: T, ifFalse: F = null as F): T | F {
    return isCurrentUrl(urlToCheck) ? ifTrue : ifFalse;
}

export function useCurrentUrl(): UseCurrentUrlReturn {
    return {
        currentUrl: readonly(currentUrlReactive),
        isCurrentUrl,
        isCurrentOrParentUrl,
        whenCurrentUrl,
    };
}

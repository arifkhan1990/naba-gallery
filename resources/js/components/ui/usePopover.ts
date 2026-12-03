import { useCallback, useEffect, useLayoutEffect, useRef, useState, type CSSProperties } from 'react';

interface PopoverOptions {
    width?: number;
    minWidth?: number;
    maxWidth?: number;
    align?: 'left' | 'right' | 'auto';
    offset?: number;
}

const useIsomorphicLayoutEffect = typeof window === 'undefined' ? useEffect : useLayoutEffect;

export function usePopover(open: boolean, close: () => void, options: PopoverOptions = {}) {
    const { align = 'left', maxWidth = Number.POSITIVE_INFINITY, minWidth = 0, offset = 8, width } = options;
    const triggerRef = useRef<HTMLButtonElement>(null);
    const panelRef = useRef<HTMLDivElement>(null);
    const closeRef = useRef(close);
    const [style, setStyle] = useState<CSSProperties>({
        position: 'fixed',
        top: 0,
        left: 0,
        visibility: 'hidden',
    });

    useEffect(() => {
        closeRef.current = close;
    });

    const reposition = useCallback(() => {
        const trigger = triggerRef.current;

        if (!trigger) return;

        const rect = trigger.getBoundingClientRect();
        const margin = 8;
        const viewportWidth = document.documentElement.clientWidth;
        const viewportHeight = document.documentElement.clientHeight;
        const targetWidth = Math.min(Math.max(width ?? rect.width, minWidth), maxWidth, viewportWidth - margin * 2);
        let left = align === 'right' ? rect.right - targetWidth : rect.left;

        if (align === 'auto' && left + targetWidth > viewportWidth - margin) {
            left = rect.right - targetWidth;
        }

        left = Math.max(margin, Math.min(left, viewportWidth - targetWidth - margin));

        const spaceBelow = viewportHeight - rect.bottom - offset - margin;
        const spaceAbove = rect.top - offset - margin;
        const panelHeight = panelRef.current?.scrollHeight ?? 0;
        const openUp = panelHeight > 0 && spaceBelow < Math.min(panelHeight, 260) && spaceAbove > spaceBelow;
        const top = openUp
            ? Math.max(margin, rect.top - offset - Math.min(panelHeight, spaceAbove))
            : rect.bottom + offset;

        setStyle({
            position: 'fixed',
            top,
            left,
            width: targetWidth,
            maxHeight: Math.max(160, openUp ? spaceAbove : spaceBelow),
            visibility: 'visible',
            zIndex: 90,
        });
    }, [align, maxWidth, minWidth, offset, width]);

    useIsomorphicLayoutEffect(() => {
        if (!open) return;

        reposition();
        const frame = requestAnimationFrame(reposition);

        return () => cancelAnimationFrame(frame);
    }, [open, reposition]);

    useEffect(() => {
        if (!open) return;

        function onPointerDown(event: PointerEvent) {
            const target = event.target as Node;

            if (triggerRef.current?.contains(target) || panelRef.current?.contains(target)) return;

            closeRef.current();
        }

        function onKeyDown(event: KeyboardEvent) {
            if (event.key !== 'Escape') return;

            closeRef.current();
            triggerRef.current?.focus();
        }

        function onViewportChange(event: Event) {
            if (event.type === 'scroll' && panelRef.current?.contains(event.target as Node)) return;

            reposition();
        }

        document.addEventListener('pointerdown', onPointerDown);
        document.addEventListener('keydown', onKeyDown);
        window.addEventListener('resize', onViewportChange);
        window.addEventListener('scroll', onViewportChange, true);

        return () => {
            document.removeEventListener('pointerdown', onPointerDown);
            document.removeEventListener('keydown', onKeyDown);
            window.removeEventListener('resize', onViewportChange);
            window.removeEventListener('scroll', onViewportChange, true);
        };
    }, [open, reposition]);

    return { panelRef, style, triggerRef };
}

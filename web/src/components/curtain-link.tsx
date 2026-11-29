'use client';

import Link from 'next/link';
import { forwardRef } from 'react';
import type { ComponentProps, MouseEvent } from 'react';
import { isInternalHref, useCurtain } from './curtain-transition';

type CurtainLinkProps = Omit<ComponentProps<typeof Link>, 'href'> & {
  href: string;
};

const CurtainLink = forwardRef<HTMLAnchorElement, CurtainLinkProps>(
  function CurtainLink({ href, onClick, ...rest }, ref) {
    const curtain = useCurtain();

    function handleClick(event: MouseEvent<HTMLAnchorElement>) {
      onClick?.(event);

      // Phase 3: new-tab gestures, external/protocol-relative hrefs, and
      // already-cancelled clicks keep normal Link/browser behaviour.
      if (!curtain || event.defaultPrevented) return;
      if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      if (!isInternalHref(href)) return;

      event.preventDefault();
      curtain.navigate(href);
    }

    return <Link ref={ref} href={href} onClick={handleClick} {...rest} />;
  },
);

export default CurtainLink;

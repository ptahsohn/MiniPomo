import React from "react";
import styled, { keyframes } from "styled-components/macro";
import { useAppSelector } from "hooks/storeHooks";

const light = {
  sky: "#f1ede3",
  rays: "#f3cfa2",
  far: "#e2dbcb",
  near: "#cfc6b2",
};
const dark = {
  sky: "#22211f",
  rays: "#6b4a2c",
  far: "#2f2d29",
  near: "#3b3832",
};

const rays =
  "M226 112L642 54L643 163zM226 112L615 269L561 365zM226 112L485 443L390 499zM226 112L284 528L175 529zM226 112L69 501L-27 447zM226 112L-105 371L-161 276zM226 112L-190 170L-191 61zM226 112L-163 -45L-109 -141zM226 112L-33 -219L62 -275zM226 112L168 -304L277 -305zM226 112L383 -277L479 -223zM226 112L557 -147L613 -52z";

/** The app's mark rising like a sun behind a tomato plant. */
const WhatsNewArt: React.FC = () => {
  const isDark = useAppSelector((s) => s.settings.enableDarkTheme);
  const c = isDark ? dark : light;
  const [ink, paper, red, leaf] = [
    "var(--color-primary)",
    "var(--color-bg-primary)",
    "var(--color-focus)",
    "var(--color-green)",
  ];

  return (
    <StyledArt
      aria-hidden="true"
      viewBox="0 0 340 214"
      preserveAspectRatio="xMidYMax slice"
      style={{ background: c.sky }}
    >
      <path d={rays} fill={c.rays} opacity="0.45" />
      <g className="sun">
        <circle
          cx="226"
          cy="112"
          r="38"
          fill={paper}
          stroke={ink}
          strokeWidth="4.5"
        />
        <path d="M226 74a38 38 0 0 0 0 76z" fill={ink} />
        <circle cx="246" cy="94" r="7.5" fill={red} />
      </g>
      <path
        d="M0 118C60 92 120 112 176 134S290 140 340 116V214H0z"
        fill={c.far}
      />
      <path
        d="M0 160C70 138 150 146 214 160S310 164 340 154V214H0z"
        fill={c.near}
      />
      <g
        fill="none"
        stroke={leaf}
        strokeWidth="3.5"
        strokeLinecap="round"
      >
        <path d="M66 186C62 150 66 112 78 74M67 150C54 146 46 138 42 128M68 126C84 122 92 114 96 104" />
      </g>
      <path
        d="M78 74c-14-2-20-12-18-24 12 2 19 11 18 24zM76 82c4-13 14-18 25-15-3 12-13 17-25 15zM67 158c10-9 21-9 29-1-8 9-20 9-29 1z"
        fill={leaf}
      />
      <circle cx="42" cy="140" r="11" fill={red} />
      <circle cx="98" cy="117" r="12" fill={red} />
      <path
        d="M37 130l5 3 5-3M42 133v-7M93 106l5 3 5-3M98 109v-7"
        fill="none"
        stroke={leaf}
        strokeWidth="2.5"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path
        d="M0 192C70 174 140 184 200 192S300 194 340 182V215H0z"
        fill={paper}
      />
    </StyledArt>
  );
};

const rise = keyframes`
  from { transform: translateY(46px); }
`;

const StyledArt = styled.svg`
  display: block;
  flex: none;
  width: 100%;
  height: min(21.4rem, 45vh);

  .sun {
    animation: ${rise} 900ms cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  @media (prefers-reduced-motion: reduce) {
    .sun {
      animation: none;
    }
  }
`;

export default WhatsNewArt;

import { css, keyframes } from "styled-components/macro";

export const lightTheme = css`
  /* Paper: ink is the accent; red marks only the focus phase. */
  --color-primary: #1a1a1a;
  --color-primary-rgb: 26, 26, 26;

  --color-focus: #c8381f;
  --color-focus-rgb: 200, 56, 31;

  --color-yellow: #4a4a4a;
  --color-yellow-rgb: 74, 74, 74;

  --color-green: #4e6e56;
  --color-green-rgb: 78, 110, 86;

  --color-pink: #b4235a;
  --color-pink-rgb: 180, 35, 90;

  --color-heading-text: #1a1a1a;
  --color-body-text: #5c5852;
  --color-disabled-text: #9c978e;

  --color-bg-primary: #fbfaf7;
  --color-bg-primary-rgb: 251, 250, 247;
  --color-bg-secondary: #f4f2ec;
  --color-bg-tertiary: #ece9e1;

  --color-bg-popper: var(--color-bg-primary);

  --color-bg-code: var(--color-bg-tertiary);

  --color-bg-ripple-primary: rgba(var(--color-primary-rgb), 0.24);
  --color-bg-ripple-green: rgba(var(--color-green-rgb), 0.24);
  --color-bg-ripple-yellow: rgba(var(--color-yellow-rgb), 0.24);

  --color-bg-input: var(--color-bg-primary);
  --color-bg-input-focus: var(--color-bg-primary);

  --color-primary-button: var(--color-bg-primary);
  --color-bg-button-normal: var(--color-bg-primary);

  --color-bg-task-list: var(--color-bg-tertiary);
  --color-bg-task-card: var(--color-bg-primary);
  --color-bg-task-card-hover: var(--color-bg-secondary);
  --color-bg-task-card-focus: var(--color-bg-primary);

  --color-titlebar-hover: rgba(0, 0, 0, 0.04);

  --color-bg-slider-thumb: var(--color-bg-primary);

  --color-border-primary: #ddd8ce;
  --color-border-secondary: #ece9e1;
  --color-border-progress: var(--color-border-primary);
  --color-border-window: var(--color-bg-primary);

  --color-border-input-primary: var(--color-border-secondary);
  --color-border-input-secondary: var(--color-border-primary);

  --color-shadow-primary: rgba(0, 0, 0, 0.16);
`;

export const darkTheme = css`
  --color-primary: #edeae3;
  --color-primary-rgb: 237, 234, 227;

  --color-focus: #f0644d;
  --color-focus-rgb: 240, 100, 77;

  --color-yellow: #b5b2ac;
  --color-yellow-rgb: 181, 178, 172;

  --color-green: #8fb197;
  --color-green-rgb: 143, 177, 151;

  --color-pink: #e3708f;
  --color-pink-rgb: 227, 112, 143;

  --color-heading-text: #edeae3;
  --color-body-text: #b5b1a9;
  --color-disabled-text: #85817a;

  --color-bg-primary: #161615;
  --color-bg-primary-rgb: 22, 22, 21;

  --color-bg-secondary: #1e1e1c;
  --color-bg-tertiary: #242422;

  --color-bg-popper: #2e2d2a;

  --color-bg-code: var(--color-bg-primary);

  --color-bg-ripple-primary: rgba(var(--color-primary-rgb), 0.24);
  --color-bg-ripple-green: rgba(var(--color-green-rgb), 0.24);
  --color-bg-ripple-yellow: rgba(var(--color-yellow-rgb), 0.24);

  --color-bg-input: #2a2927;
  --color-bg-input-focus: #2a2927;

  --color-primary-button: #161615;
  --color-bg-button-normal: #2a2927;

  --color-bg-task-list: var(--color-bg-secondary);
  --color-bg-task-card: #2a2927;
  --color-bg-task-card-hover: #302f2c;
  --color-bg-task-card-focus: #34332f;

  --color-titlebar-hover: rgba(255, 255, 255, 0.08);

  --color-bg-slider-thumb: var(--color-bg-tertiary);

  --color-border-primary: rgba(255, 255, 255, 0.12);
  --color-border-secondary: rgba(255, 255, 255, 0.04);
  --color-border-progress: rgba(var(--color-primary-rgb), 0.16);
  --color-border-window: #2e2d2a;

  --color-border-input-primary: transparent;
  --color-border-input-secondary: transparent;

  --color-shadow-primary: rgba(0, 0, 0, 0.24);
`;

const enterFromLeft = keyframes`
    0% {
      opacity: 0;
      transform: translateX(-2rem);
    }

    100% {
      opacity: 1;
      transform: translateX(0);
    }
`;

const enterFromRight = keyframes`
    0% {
      opacity: 0;
      transform: translateX(2rem);
    }

    100% {
      opacity: 1;
      transform: translateX(0);
    }
`;

export const themes = {
  color: {
    close: "#f17e00",
  },
  easing: "ease",
  transition: "all 140ms ease",
  enterFromLeft,
  enterFromRight,
};

import "@testing-library/jest-dom/vitest";

// jsdom does not implement canvas 2D contexts; the landing page must safely fall
// back to its text wordmark when no context is available.
Object.defineProperty(HTMLCanvasElement.prototype, "getContext", {
  value: () => null,
  configurable: true,
  writable: true,
});

// jsdom does not implement scrolling APIs used by the router and TOC links.
Object.defineProperty(window, "scrollTo", {
  value: () => undefined,
  configurable: true,
  writable: true,
});

Object.defineProperty(Element.prototype, "scrollIntoView", {
  value: () => undefined,
  configurable: true,
  writable: true,
});

if (typeof window.matchMedia !== "function") {
  Object.defineProperty(window, "matchMedia", {
    value: (query: string) => ({
      matches: false,
      media: query,
      onchange: null,
      addListener: () => undefined,
      removeListener: () => undefined,
      addEventListener: () => undefined,
      removeEventListener: () => undefined,
      dispatchEvent: () => false,
    }),
    configurable: true,
    writable: true,
  });
}

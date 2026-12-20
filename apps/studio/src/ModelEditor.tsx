import { useRef, useState } from "react";
import type { KeyboardEvent as ReactKeyboardEvent } from "react";
import type { CompletionItem } from "./model";

interface ModelEditorProps {
  value: string;
  onChange: (value: string) => void;
  breakpoints: number[];
  onToggleBreakpoint: (line: number) => void;
  fetchCompletions: (
    line: number,
    column: number,
  ) => Promise<CompletionItem[]>;
}

export function ModelEditor({
  value,
  onChange,
  breakpoints,
  onToggleBreakpoint,
  fetchCompletions,
}: ModelEditorProps) {
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const gutterRef = useRef<HTMLDivElement>(null);
  const [completions, setCompletions] = useState<CompletionItem[] | null>(null);
  const [selectedIndex, setSelectedIndex] = useState(0);
  const [completionError, setCompletionError] = useState<string | null>(null);
  const lineCount = Math.max(1, value.split("\n").length);

  const openCompletions = async () => {
    const textarea = textareaRef.current;
    if (!textarea) return;
    const cursor = textarea.selectionStart ?? value.length;
    const before = value.slice(0, cursor);
    const lines = before.split("\n");
    const line = lines.length;
    const column = lines[lines.length - 1].length;
    setCompletionError(null);
    try {
      const items = await fetchCompletions(line, column);
      setCompletions(items);
      setSelectedIndex(0);
      if (items.length === 0) {
        setCompletionError("No suggestions");
      }
    } catch (error) {
      setCompletions(null);
      setCompletionError(
        error instanceof Error ? error.message : String(error),
      );
    }
  };

  const insertCompletion = (item: CompletionItem) => {
    const textarea = textareaRef.current;
    const cursor = textarea?.selectionStart ?? value.length;
    const before = value.slice(0, cursor);
    const match = /[A-Za-z0-9_.]*$/.exec(before);
    const tokenLength = match ? match[0].length : 0;
    const insertion = item.insert_text ?? item.label;
    const next =
      value.slice(0, cursor - tokenLength) + insertion + value.slice(cursor);
    onChange(next);
    setCompletions(null);
    setSelectedIndex(0);
    const nextCursor = cursor - tokenLength + insertion.length;
    window.setTimeout(() => {
      const current = textareaRef.current;
      if (current) {
        current.focus();
        current.setSelectionRange(nextCursor, nextCursor);
      }
    }, 0);
  };

  const onKeyDown = (event: ReactKeyboardEvent<HTMLTextAreaElement>) => {
    if ((event.ctrlKey || event.metaKey) && event.code === "Space") {
      event.preventDefault();
      void openCompletions();
      return;
    }
    if (!completions) return;
    if (event.key === "ArrowDown") {
      event.preventDefault();
      setSelectedIndex((index) =>
        completions.length ? (index + 1) % completions.length : 0,
      );
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      setSelectedIndex((index) =>
        completions.length
          ? (index - 1 + completions.length) % completions.length
          : 0,
      );
    } else if (event.key === "Enter" || event.key === "Tab") {
      if (completions.length > 0) {
        event.preventDefault();
        insertCompletion(completions[selectedIndex] ?? completions[0]);
      }
    } else if (event.key === "Escape") {
      event.preventDefault();
      setCompletions(null);
    }
  };

  return (
    <div className="model-editor-wrapper">
      <div className="editor-gutter" ref={gutterRef} aria-label="Line numbers">
        {Array.from({ length: lineCount }, (_, index) => {
          const line = index + 1;
          const active = breakpoints.includes(line);
          return (
            <button
              key={line}
              type="button"
              className={`line-number ${active ? "breakpoint" : ""}`}
              aria-label={`Toggle breakpoint line ${line}`}
              aria-pressed={active}
              onClick={() => onToggleBreakpoint(line)}
            >
              {line}
              {active ? " ●" : ""}
            </button>
          );
        })}
      </div>
      <div className="editor-surface">
        <div className="editor-toolbar">
          <button type="button" onClick={() => void openCompletions()}>
            Complete suggestions
          </button>
          {completionError && (
            <span className="editor-completion-error">{completionError}</span>
          )}
        </div>
        <textarea
          ref={textareaRef}
          aria-label="Model source"
          className="model-editor"
          spellCheck={false}
          value={value}
          onChange={(event) => {
            setCompletions(null);
            onChange(event.target.value);
          }}
          onKeyDown={onKeyDown}
          onScroll={(event) => {
            if (gutterRef.current) {
              gutterRef.current.scrollTop = event.currentTarget.scrollTop;
            }
          }}
        />
        {completions && completions.length > 0 && (
          <ul
            className="completion-list"
            role="listbox"
            aria-label="Suggestions"
          >
            {completions.map((item, index) => (
              <li key={`${item.kind}:${item.label}`}>
                <button
                  type="button"
                  role="option"
                  aria-selected={index === selectedIndex}
                  className={index === selectedIndex ? "selected" : ""}
                  onMouseDown={(event) => event.preventDefault()}
                  onClick={() => insertCompletion(item)}
                >
                  <span className="completion-label">{item.label}</span>
                  <span className="completion-kind">{item.kind}</span>
                  {item.detail && (
                    <span className="completion-detail">{item.detail}</span>
                  )}
                </button>
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}

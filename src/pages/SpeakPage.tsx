import { useEffect } from "react";
import { Link } from "react-router-dom";
import PageHeader from "../components/PageHeader";
import Inspector from "../components/Inspector";
import TransportBar from "../components/TransportBar";
import { EmptyState } from "../components/ui";
import { useModels } from "../state/models";
import { useSpeech } from "../state/speech";

export default function SpeakPage() {
  const { installed, loading, loadFailed } = useModels();
  const { text, setText, generate, stop } = useSpeech();

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Enter" && e.metaKey) {
        e.preventDefault();
        generate();
      } else if (e.key === "Escape") {
        stop();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [generate, stop]);

  return (
    <>
      <PageHeader title="Speak" />
      <div className="flex min-h-0 flex-1">
        <div className="relative flex min-w-0 flex-1 flex-col">
          {loadFailed && installed.length === 0 ? (
            <EmptyState title="Could not load models">Restart the app to try again.</EmptyState>
          ) : !loading && installed.length === 0 ? (
            <EmptyState title="No models yet">
              <Link to="/models" className="rounded underline">
                Download a model
              </Link>{" "}
              to start turning text into speech.
            </EmptyState>
          ) : (
            <>
              <textarea
                aria-label="Text to speak"
                autoFocus
                className="min-h-0 flex-1 resize-none bg-transparent px-6 py-5 text-[15px] leading-relaxed focus-visible:outline-1 focus-visible:-outline-offset-1 focus-visible:outline-primary/40"
                placeholder="Type or paste the text you want to hear…"
                value={text}
                onChange={(e) => setText(e.target.value)}
              />
              <p className="px-4 pb-2 text-right text-[11px] tabular-nums text-muted-foreground">
                {text.length.toLocaleString()} characters
              </p>
            </>
          )}
        </div>
        <Inspector />
      </div>
      <TransportBar />
    </>
  );
}

import { Trash2 } from "lucide-react";
import { ConfirmButton, EmptyState, Group, Row } from "../ui";
import { useModels } from "../../state/models";
import { useSpeech } from "../../state/speech";
import { describe, matches } from "./describe";

export default function InstalledList({ query }: { query: string }) {
  const { installed, remove } = useModels();
  const speech = useSpeech();
  const shown = installed.filter((m) => matches(m, query));

  if (!shown.length) {
    return (
      <EmptyState title={installed.length ? "No matches" : "Nothing installed"}>
        {!installed.length && "Get a model from the Catalog tab."}
      </EmptyState>
    );
  }
  return (
    <Group>
      {shown.map((model) => (
        <Row
          key={model.id}
          title={model.name}
          detail={<span title={model.description}>{describe(model)}</span>}
          actions={
            model.engine !== "clone" && (
              <ConfirmButton
                label={
                  <>
                    <Trash2 size={14} /> Remove
                  </>
                }
                confirmLabel="Remove?"
                disabled={speech.generating && speech.modelId === model.id}
                onConfirm={() => remove(model.id)}
              />
            )
          }
        />
      ))}
    </Group>
  );
}

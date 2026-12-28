import { Loader2 } from "lucide-react";
import PageHeader from "../components/PageHeader";
import InstalledList from "../components/models/InstalledList";
import CatalogList from "../components/models/CatalogList";
import HuggingFaceList from "../components/models/HuggingFaceList";
import { Segmented, TextInput } from "../components/ui";
import { useModels } from "../state/models";

const tabs = [
  { value: "installed", label: "Installed" },
  { value: "catalog", label: "Catalog" },
  { value: "huggingface", label: "Hugging Face" },
] as const;

export default function ModelsPage() {
  const { loading, tab, setTab, query, setQuery } = useModels();

  return (
    <>
      <PageHeader title="Models" />
      <div className="flex shrink-0 flex-wrap items-center gap-3 px-4 pt-3">
        <Segmented
          label="Model source"
          options={[...tabs]}
          value={tab ?? "catalog"}
          onChange={setTab}
        />
        <div className="ml-auto w-56">
          <TextInput
            type="search"
            aria-label="Search models"
            placeholder="Search models…"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
        </div>
      </div>
      <div className="min-h-0 flex-1 space-y-3 overflow-y-auto p-4">
        {loading ? (
          <div role="status" aria-label="Loading" className="flex justify-center py-10">
            <Loader2 size={20} className="animate-spin text-muted-foreground" />
          </div>
        ) : tab === "installed" ? (
          <InstalledList query={query} />
        ) : tab === "catalog" ? (
          <CatalogList query={query} />
        ) : (
          <HuggingFaceList query={query} />
        )}
      </div>
    </>
  );
}

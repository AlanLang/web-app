import { createFileRoute } from "@tanstack/react-router";

function IndexPage() {
  return (
    <div className="flex items-center justify-center min-h-screen">
      IndexPage
    </div>
  );
}

export const Route = createFileRoute("/")({
  component: IndexPage,
});

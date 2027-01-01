import { Sidebar } from "./components/Sidebar";
import { ToastContainer } from "./components/Toast";
import { useReplayXInit } from "./hooks/useReplayXInit";
import { AudioDevices } from "./pages/AudioDevices";
import { Dashboard } from "./pages/Dashboard";
import { ObsOverlay } from "./pages/ObsOverlay";
import { Recordings } from "./pages/Recordings";
import { Settings } from "./pages/Settings";
import { Soundboard } from "./pages/Soundboard";
import { useReplayXStore } from "./stores/useReplayXStore";

function PageContent() {
  const activePage = useReplayXStore((s) => s.activePage);
  switch (activePage) {
    case "dashboard":
      return <Dashboard />;
    case "soundboard":
      return <Soundboard />;
    case "recordings":
      return <Recordings />;
    case "overlay":
      return <ObsOverlay />;
    case "devices":
      return <AudioDevices />;
    case "settings":
      return <Settings />;
  }
}

export function App() {
  useReplayXInit();

  return (
    <div className="h-screen w-screen flex bg-[#0B0D12] text-white overflow-hidden">
      <Sidebar />
      <main className="flex-1 h-full overflow-y-auto px-7 py-6">
        <div className="max-w-6xl mx-auto">
          <PageContent />
        </div>
      </main>
      <ToastContainer />
    </div>
  );
}

export default App;

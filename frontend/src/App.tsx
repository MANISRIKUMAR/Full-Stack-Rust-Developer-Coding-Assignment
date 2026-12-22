import { AdminView } from "./components/AdminView";
import { Header } from "./components/Header";
import { LoginView } from "./components/LoginView";
import { StaffView } from "./components/StaffView";
import { AuthProvider, useAuth } from "./context/AuthContext";

function AppContent() {
  const { user, initializing } = useAuth();

  if (initializing) {
    return (
      <div className="app-shell">
        <Header />
        <main className="container container-narrow">
          <div className="card">
            <p className="muted" style={{ margin: 0 }}>
              Restoring session...
            </p>
          </div>
        </main>
      </div>
    );
  }

  return (
    <div className="app-shell">
      <Header />
      {!user ? (
        <LoginView />
      ) : user.role === "admin" ? (
        <AdminView />
      ) : (
        <StaffView />
      )}
    </div>
  );
}

export function App() {
  return (
    <AuthProvider>
      <AppContent />
    </AuthProvider>
  );
}

export default App;

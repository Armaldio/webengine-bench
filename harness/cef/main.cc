// Minimal CEF off-screen (windowless) host for the benchmark.
// Env: BENCH_URL, BENCH_OUT (dir), BENCH_SHOT_AFTER_MS (0 = no screenshot), BENCH_GPU=1 (use shared-texture path too).
// Writes: $BENCH_OUT/host.json {first_frame_epoch_ms, paints[], paints_accelerated, size}, shot.bgra + shot.size.
// Exits when $BENCH_OUT/stop exists. Chromium switches are taken from argv (CEF parses them itself).
#include <sys/stat.h>
#include <atomic>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>

#include "include/cef_app.h"
#include "include/cef_browser.h"
#include "include/cef_client.h"
#include "include/cef_command_line.h"
#include "include/wrapper/cef_helpers.h"

static const int W = 800, H = 600;
static std::string env(const char* k, const char* d = "") { const char* v = getenv(k); return v ? v : d; }
static double now_ms() { return std::chrono::duration<double, std::milli>(std::chrono::system_clock::now().time_since_epoch()).count(); }
static bool exists(const std::string& p) { struct stat st; return stat(p.c_str(), &st) == 0; }

struct HostState {
  std::string out = env("BENCH_OUT", ".");
  int shot_after_ms = atoi(env("BENCH_SHOT_AFTER_MS", "0").c_str());
  std::vector<double> paints;
  long accelerated = 0;
  double first_frame = 0; bool shot_done = false;
  std::vector<unsigned char> last; int lw = 0, lh = 0;
} S;

static void write_host_json() {
  FILE* f = fopen((S.out + "/host.json.tmp").c_str(), "w"); if (!f) return;
  fprintf(f, "{\"first_frame_epoch_ms\":%.3f,\"paints_accelerated\":%ld,\"frame_size\":[%d,%d],\"paints\":[", S.first_frame, S.accelerated, S.lw, S.lh);
  for (size_t i = 0; i < S.paints.size(); i++) fprintf(f, "%s%.2f", i ? "," : "", S.paints[i]);
  fprintf(f, "]}"); fclose(f); rename((S.out + "/host.json.tmp").c_str(), (S.out + "/host.json").c_str());
}
static void write_shot() {
  if (S.last.empty()) return;
  FILE* f = fopen((S.out + "/shot.bgra").c_str(), "wb"); fwrite(S.last.data(), 1, S.last.size(), f); fclose(f);
  f = fopen((S.out + "/shot.size").c_str(), "w"); fprintf(f, "%d %d", S.lw, S.lh); fclose(f);
  S.shot_done = true;
}

class Tick : public CefTask {
 public:
  void Execute() override {
    if (S.shot_after_ms > 0 && !S.shot_done && S.first_frame > 0 && now_ms() - S.first_frame >= S.shot_after_ms) write_shot();
    if (exists(S.out + "/stop")) { write_host_json(); CefQuitMessageLoop(); return; }
    CefPostDelayedTask(TID_UI, new Tick(), 100);
  }
  IMPLEMENT_REFCOUNTING(Tick);
};

class Client : public CefClient, public CefRenderHandler, public CefLoadHandler, public CefDisplayHandler, public CefLifeSpanHandler {
 public:
  CefRefPtr<CefRenderHandler> GetRenderHandler() override { return this; }
  CefRefPtr<CefLoadHandler> GetLoadHandler() override { return this; }
  CefRefPtr<CefDisplayHandler> GetDisplayHandler() override { return this; }
  CefRefPtr<CefLifeSpanHandler> GetLifeSpanHandler() override { return this; }
  // CefRenderHandler
  void GetViewRect(CefRefPtr<CefBrowser>, CefRect& r) override { r = CefRect(0, 0, W, H); }
  void OnPaint(CefRefPtr<CefBrowser>, PaintElementType type, const RectList&, const void* buf, int w, int h) override {
    if (type != PET_VIEW) return;
    double t = now_ms();
    if (S.first_frame == 0) { S.first_frame = t; printf("[cefhost] first OnPaint %dx%d\n", w, h); fflush(stdout); }
    S.paints.push_back(t);
    // keep the latest frame for the screenshot (copy only when a shot is pending: avoids skewing the paint cost)
    if (S.shot_after_ms > 0 && !S.shot_done) { S.last.assign((const unsigned char*)buf, (const unsigned char*)buf + (size_t)w * h * 4); S.lw = w; S.lh = h; }
    else { S.lw = w; S.lh = h; }
  }
  void OnAcceleratedPaint(CefRefPtr<CefBrowser>, PaintElementType type, const RectList&, const CefAcceleratedPaintInfo&) override {
    if (type != PET_VIEW) return;
    double t = now_ms(); if (S.first_frame == 0) { S.first_frame = t; printf("[cefhost] first OnAcceleratedPaint\n"); fflush(stdout); }
    S.paints.push_back(t); S.accelerated++;
  }
  // CefLoadHandler
  void OnLoadEnd(CefRefPtr<CefBrowser>, CefRefPtr<CefFrame> f, int code) override {
    if (f->IsMain()) { printf("[cefhost] loaded %s (http %d)\n", f->GetURL().ToString().c_str(), code); fflush(stdout); }
  }
  void OnLoadError(CefRefPtr<CefBrowser>, CefRefPtr<CefFrame>, ErrorCode e, const CefString& t, const CefString& u) override {
    printf("[cefhost] LOAD ERROR %d %s %s\n", (int)e, t.ToString().c_str(), u.ToString().c_str()); fflush(stdout);
  }
  // CefDisplayHandler
  bool OnConsoleMessage(CefRefPtr<CefBrowser>, cef_log_severity_t, const CefString& m, const CefString&, int) override {
    printf("[console] %s\n", m.ToString().c_str()); fflush(stdout); return false;
  }
  void OnBeforeClose(CefRefPtr<CefBrowser>) override { CefQuitMessageLoop(); }
  IMPLEMENT_REFCOUNTING(Client);
};

class App : public CefApp, public CefBrowserProcessHandler {
 public:
  CefRefPtr<CefBrowserProcessHandler> GetBrowserProcessHandler() override { return this; }
  void OnContextInitialized() override {
    CefWindowInfo wi; wi.SetAsWindowless(0);
    if (env("BENCH_GPU") == "1") wi.shared_texture_enabled = true;
    CefBrowserSettings bs; bs.windowless_frame_rate = 60;
    CefBrowserHost::CreateBrowser(wi, new Client(), env("BENCH_URL", "about:blank"), bs, nullptr, nullptr);
    CefPostDelayedTask(TID_UI, new Tick(), 100);
  }
  IMPLEMENT_REFCOUNTING(App);
};

int main(int argc, char** argv) {
  CefMainArgs args(argc, argv);
  CefRefPtr<App> app = new App();
  int code = CefExecuteProcess(args, app, nullptr);
  if (code >= 0) return code;  // helper (renderer/gpu/utility) process
  CefSettings st; st.no_sandbox = true; st.windowless_rendering_enabled = true; st.log_severity = LOGSEVERITY_WARNING;
  CefString(&st.cache_path) = S.out + "/cef-cache";   // per-run cache => no state carried between runs
  CefString(&st.root_cache_path) = S.out + "/cef-cache";
  if (!CefInitialize(args, st, app, nullptr)) { fprintf(stderr, "CefInitialize failed\n"); return 1; }
  CefRunMessageLoop();
  write_host_json();
  CefShutdown();
  return 0;
}

import { tone } from "./theme";
import { mount, signal, Text, View, Scroll } from "nsh";
import { Button, Input } from "nsh/base";
import { Window } from "nsh/desktop";
import { Dock } from "keydock-native";

type Device = {
  name: string;
  path: string;
  usb: string;
  versions: string;
  options: string[];
  remaining?: number;
  retries?: number;
  min?: number;
  pin?: boolean;
};
type Prompt = { kind: string; title: string; items: string[] };
function button(label: string, press: () => void, variant = "secondary") {
  const danger = variant === "danger",
    primary = variant === "primary";
  return (
    <Button
      onPress={press}
      style={{
        backgroundColor: danger
          ? "#a20e2b"
          : tone(primary ? "primary" : "secondary"),
        borderColor: danger ? "#ff879d" : tone(primary ? "primary" : "border"),
        borderWidth: 2,
        borderRadius: 7,
        paddingHorizontal: 16,
        paddingVertical: 10,
      }}
    >
      <Text
        style={{
          fontSize: 16,
          fontWeight: "600",
          color: danger
            ? "#ffffff"
            : tone(primary ? "primary-foreground" : "secondary-foreground"),
        }}
      >
        {label}
      </Text>
    </Button>
  );
}
function metric(label: string, value: string) {
  return (
    <View
      style={{
        flex: 1,
        gap: 7,
        padding: 16,
        borderRadius: 8,
        borderWidth: 1,
        borderColor: tone("border"),
        backgroundColor: tone("muted"),
      }}
    >
      <Text style={{ color: tone("muted-foreground"), fontSize: 15 }}>
        {label}
      </Text>
      <Text
        style={{ fontSize: 26, fontWeight: "700", color: tone("foreground") }}
      >
        {value}
      </Text>
    </View>
  );
}
function App() {
  const keys = signal<Device[]>([]),
    notice = signal("正在查找安全密钥…"),
    question = signal<Prompt | null>(null);
  let last = "",
    previous = "",
    secret = "",
    waiting = true;
  function start(action = "scan", path = "") {
    if (Dock.start(action, path)) {
      waiting = true;
      notice.set(action === "scan" ? "正在扫描…" : "正在连接…");
    }
  }
  function answer(value?: string) {
    secret = "";
    question.set(null);
    previous = "";
    if (value === undefined) Dock.cancel();
    else Dock.answer(value);
  }
  function tick() {
    const raw = Dock.question();
    if (raw !== previous) {
      previous = raw;
      secret = "";
      question.set(raw ? JSON.parse(raw) : null);
    }
    if (waiting && !Dock.busy()) {
      waiting = false;
      const result = Dock.read();
      if (result) {
        const data = JSON.parse(result);
        if (last !== result) {
          keys.set(data.keys);
          last = result;
        }
        notice.set(
          data.message ||
            (data.keys.length
              ? data.keys.length + " 把密钥已连接"
              : "请插入 FIDO 安全密钥，点击重新扫描"),
        );
      }
    }
  }
  start();
  setInterval(tick, 120);
  function card(k: Device) {
    return (
      <View
        style={{
          padding: 24,
          gap: 18,
          borderRadius: 8,
          borderWidth: 1,
          borderColor: tone("border"),
          backgroundColor: tone("background"),
        }}
      >
        <Text style={{ color: tone("muted-foreground"), fontSize: 15 }}>
          {k.usb + "    /    " + k.versions}
        </Text>
        <Text style={{ color: tone("foreground"), fontSize: 24 }}>
          {k.name}
        </Text>
        <View style={{ flexDirection: "row", gap: 10 }}>
          {metric(
            "剩余通行密钥",
            k.remaining != null && k.remaining >= 0 ? String(k.remaining) : "—",
          )}
          {metric(
            "PIN 状态",
            k.pin == null ? "—" : k.pin ? "已设置" : "未设置",
          )}
          {metric(
            "剩余尝试",
            k.retries != null && k.retries >= 0 ? String(k.retries) : "—",
          )}
          {metric("最小长度", String(k.min || "—"))}
        </View>
        <View style={{ flexDirection: "row", gap: 10, flexWrap: "wrap" }}>
          {k.options.includes("credMgmt")
            ? button("管理通行密钥", () => start("accounts", k.path), "primary")
            : null}
          {k.options.includes("clientPin")
            ? button(k.pin ? "修改 PIN" : "设置 PIN", () =>
                start("pin", k.path),
              )
            : null}
          {k.options.includes("setMinPINLength")
            ? button("最小 PIN 长度", () => start("minimum", k.path))
            : null}
        </View>
        <Text style={{ fontSize: 15, color: tone("muted-foreground") }}>
          {k.options.join("   ·   ")}
        </Text>
      </View>
    );
  }
  function form(q: Prompt) {
    return (
      <View
        style={{
          backgroundColor: tone("background"),
          padding: 24,
          gap: 16,
          borderRadius: 8,
          borderWidth: 1,
          borderColor: tone("border"),
        }}
      >
        <Text style={{ fontSize: 20, color: tone("foreground") }}>
          {q.title}
        </Text>
        {q.kind === "pin" ? (
          <Input
            style={{
              borderColor: tone("border"),
              borderWidth: 2,
              backgroundColor: tone("secondary"),
              color: tone("foreground"),
            }}
            masked
            autoFocus
            autoComplete="off"
            autoCorrect={false}
            placeholder="PIN"
            onChange={(e) => {
              secret = e.value;
            }}
          />
        ) : null}
        {q.items.map((item, i) => button(item, () => answer(String(i))))}
        <View style={{ flexDirection: "row", gap: 12 }}>
          {button("取消", () => answer())}
          {q.kind === "pin"
            ? button("继续", () => answer(secret), "primary")
            : null}
          {q.kind === "confirm"
            ? button("确认执行", () => answer("yes"), "danger")
            : null}
        </View>
      </View>
    );
  }
  return (
    <View style={{ flex: 1, backgroundColor: tone("muted") }}>
      <View
        style={{
          padding: 26,
          backgroundColor: tone("background"),
          flexDirection: "row",
          alignItems: "center",
          justifyContent: "space-between",
        }}
      >
        <View style={{ gap: 7 }}>
          <Text style={{ fontSize: 30, color: tone("foreground") }}>
            KeyDock
          </Text>
          <Text style={{ color: tone("muted-foreground") }}>{notice()}</Text>
        </View>
        {button("重新扫描", () => start(), "secondary")}
      </View>
      <Scroll style={{ flex: 1 }}>
        <View style={{ padding: 22, gap: 16 }}>
          {question() ? form(question()!) : keys().map(card)}
          <Text style={{ color: tone("muted-foreground"), fontSize: 15 }}>
            FIDO2 / 本地管理 · 请勿向任何人透露 PIN
          </Text>
        </View>
      </Scroll>
    </View>
  );
}
mount(() => (
  <Window id="main" title="KeyDock" defaultSize={{ width: 760, height: 570 }}>
    {App}
  </Window>
));

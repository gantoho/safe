这是一个为 **Dioxus** 量身打造的现代化 UI 组件库设计方案，名字就叫 **Ctrl**。  
整体思路是：**用 Rust 的类型系统与所有权机制保证安全与性能，用 Dioxus 的响应式信号驱动视图，用极简的声明式 API 实现“零心智负担”的组合式开发。**

---

## 1. 核心设计理念

**Ctrl = Control + Creativity**  
掌控复杂度，释放创造力。

- **类型即文档**：每一个属性、每一个回调都是强类型的，编译器帮你写文档。
- **信号原生**：组件状态与 Dioxus 的 `Signal` 体系无缝结合，没有额外的状态管理层。
- **分层架构**：行为（behavior）与外观（style）彻底解耦，用组合替代配置。
- **声明式优先，函数式补强**：99% 的场景用 RSX 标签，1% 的动态极端场景提供 Builder/函数式 API。
- **零锁状态**：利用 Rust 的所有权规则和 `Copy` 信号，告别全局可变状态的竞态问题。
- **跨平台一致体验**：同一套组件在 Web/Desktop/Mobile 上拥有统一的交互与视觉，同时允许平台级微调。

---

## 2. 架构总览

```
┌─────────────────────────────────────┐
│          Ctrl App / Theme            │  ← 全局主题 Provider，CSS 变量注入
├─────────────────────────────────────┤
│         Composite Components         │  ← 业务级组件（如 DataGrid, Form）
│   ┌─────────────────────────────┐    │
│   │   Primitive Components      │    │  ← 无样式行为组件 (Button, Dialog)
│   │  (基于 Dioxus Signals)      │    │
│   └─────────────────────────────┘    │
│   ┌─────────────────────────────┐    │
│   │   Styled Variants (预设样式) │    │  ← 通过 `ctrl_style!` 宏生成的变体
│   └─────────────────────────────┘    │
├─────────────────────────────────────┤
│         Platform Adapters            │  ← Web (DOM), Desktop (WebView), Mobile
└─────────────────────────────────────┘
```

**核心原则：基元组件（Primitives）只负责行为、可访问性和状态，不包含任何视觉样式。**  
视觉层通过 **variant（变体）** 和 **全局主题** 注入，用户可以完全替换视觉实现而不破坏交互逻辑。

---

## 3. 组件分类与全景图

Ctrl 提供 **40+ 组件**，按用途分为 6 大类，每类都包含基元组件和预设变体。

| 类别         | 组件列表                                                     |
| ------------ | ------------------------------------------------------------ |
| **布局**     | `Flex`, `Grid`, `Stack`, `Container`, `Splitter`, `AspectRatio` |
| **表单**     | `Input`, `Textarea`, `Select`, `Checkbox`, `Radio`, `Switch`, `Slider`, `DatePicker`, `FileUpload`, `Autocomplete` |
| **数据展示** | `Table`, `List`, `Card`, `Badge`, `Avatar`, `Tag`, `Progress`, `Skeleton` |
| **反馈**     | `Dialog`, `Drawer`, `Popover`, `Tooltip`, `Toast`, `Alert`, `Modal` |
| **导航**     | `Breadcrumb`, `Menu`, `Tabs`, `Pagination`, `Stepper`, `Navbar` |
| **通用**     | `Button`, `IconButton`, `Link`, `Collapse`, `Divider`, `ScrollArea` |

每个组件都具备：
- 完整的键盘导航（符合 WAI-ARIA）
- 焦点管理
- RTL 支持
- 跨平台事件统一（`onclick`, `onkeydown` 等在桌面端映射为系统事件）

---

## 4. 统一的 API 风格：属性宏 + 结构体 Props

所有组件共享一套 API 范式，新用户学习一个组件即可举一反三。

### 4.1 属性声明
用 `#[ctrl_props]` 属性宏，在组件的 Props 结构体上定义：

```rust
#[ctrl_props]
pub struct ButtonProps<'a> {
    /// 按钮变体：filled, outlined, text, ghost
    #[props(default = "filled")]
    pub variant: ButtonVariant,
    /// 颜色主题
    pub color: Signal<Color>,
    /// 是否加载中
    #[props(default = false)]
    pub loading: bool,
    /// 点击事件
    pub on_click: EventHandler<'a, MouseEvent>,
    /// 子内容
    pub children: Element<'a>,
}
```

宏会自动生成 Builder，但**不强制**使用 Builder。你既可以用声明式 RSX 传参，也能用链式函数：

```rust
// 声明式
rsx! { Button { variant: "outlined", on_click: move |_| {}, "提交" } }

// 函数式（Builder）
Button::new()
    .variant(ButtonVariant::Outlined)
    .on_click(move |_| {})
    .children("提交")
    .render()
```

### 4.2 一致的事件处理
所有交互事件统一为 `EventHandler<T>`，支持 `async` 闭包，由内部运行时自动 spawn。

### 4.3 子组件组合
复合组件（如 `Table`）使用 slots 模式：
```rust
rsx! {
    Table {
        columns: ...,
        data: ...,
        Table.Header { ... }
        Table.Body { ... }
        Table.Footer { ... }
    }
}
```

---

## 5. 高自由度：行为与样式彻底分离

### 5.1 无样式基元 (Headless Primitives)
`ctrl::primitives::Button` 只管理 `pressed`、`hover`、`focus` 等状态和 ARIA 属性，不产出任何 `class` 或 `style`。  
用户完全掌控渲染：

```rust
use ctrl::primitives::Button as CtrlButton;

rsx! {
    CtrlButton {
        on_click: move |_| {},
        // 自定义渲染 children 为接收状态的函数
        children: |state: ButtonState| rsx! {
            div {
                class: if state.pressed { "my-pressed" } else { "my-normal" },
                "点我"
            }
        }
    }
}
```

这种方式被称作 **Render Prop**，给予无限样式自由度。

### 5.2 样式变体 (Styled Variants)
Ctrl 提供 `ctrl::styled` 模块，使用 `ctrl_style!` 宏基于预设设计令牌生成美观组件：

```rust
use ctrl::styled::Button;

rsx! { Button { variant: "primary", "立刻开始" } }
```

生成的 Button 带有完整的主题 class，用户只需在全局引入主题 CSS 即可。

### 5.3 主题系统
主题基于 **Design Tokens**，通过 Dioxus 的 `provide_context` 注入：

```rust
// 全局
use ctrl::Theme;

rsx! {
    Theme { color_scheme: ColorScheme::Dark, radius: 8.0,
        // 你的应用
    }
}
```

组件内部通过 `use_context::<Theme>()` 读取令牌，动态生成内联样式或 CSS 变量，因此可以**局部覆盖**主题：

```rust
rsx! {
    Theme { color_scheme: ColorScheme::Light,
        Button { variant: "primary", "浅色按钮" }
    }
}
```

---

## 6. Rust 特性深度应用

### 6.1 零成本抽象的类型安全
- **枚举约束属性**：`ButtonVariant`、`ColorScheme`、`Size` 等全部是枚举，不会出现字符串拼写错误。
- **编译时样式校验**：`ctrl_style!` 宏在编译期检查变体组合是否合法。
- **Ownership 避免全局状态**：局部状态用 `use_signal`，跨组件通信用 `Signal<T>` 配合 `Copy` 传递，无需 `Rc<RefCell<>>`。

### 6.2 并发与异步
利用 Rust 的 `async`，Ctrl 的 `Toast`、`Dialog` 等可以通过命令式函数调用：

```rust
// 声明式：直接写在 RSX 中
rsx! { Toast { id: "toast1", message: "保存成功" } }

// 函数式：在事件处理中动态弹出
let toasts = use_toast();
toasts.show("保存成功", ToastVariant::Success, Duration::from_secs(3)).await;
```

内部使用 `use_coroutine` 管理异步状态，不阻塞 UI。

### 6.3 宏简化样板代码
- `#[ctrl_props]` 生成 Props、Builder 和默认实现
- `ctrl_style!` 批量生成主题变体组件
- `ctrl_icons!` 安全引用图标集，编译时检查图标名称

---

## 7. 美观与一致性：Ctrl Design System

### 7.1 设计原则
- **清晰**：基于 4px 网格，视觉层级明确
- **灵活**：支持 3 级圆角、6 种阴影、完整暗黑模式
- **可访问**：色彩对比度满足 WCAG AA 标准

### 7.2 内置预设
Ctrl 内置两套完整主题：**Ocean**（沉稳科技蓝）与 **Forest**（自然护眼绿），可通过一行配置切换。

### 7.3 图标库
与 `dioxus-free-icons` 深度集成，同时提供 200+ 自定义图标，使用 `Icon` 组件统一调用。

---

## 8. 新用户零心智负担上手

1. **一行依赖**  
   `Cargo.toml` 添加 `ctrl = { version = "0.1", features = ["full"] }`

2. **脚手架模板**  
   `dx new my-app --template ctrl`

3. **即时预览**  
   在 `main.rs` 中写入：
   ```rust
   use ctrl::prelude::*;
   fn app() -> Element {
       rsx! {
           Theme { color_scheme: ColorScheme::System,
               Button { variant: "primary", "Hello Ctrl" }
           }
       }
   }
   ```
   保存即热更新。

4. **智能感知**  
   所有组件均配备完整的文档注释，编辑器悬停即显使用示例、属性说明和可访问性提示。

5. **交互式文档**  
   官网提供每个组件的实时代码沙箱，可在线调整属性并查看效果。

---

## 9. 声明式与函数式双重用法（示例）

以 `Dialog` 为例：

### 声明式用法
```rust
let mut open = use_signal(|| false);
rsx! {
    Button { on_click: move |_| open.set(true), "打开对话框" }
    Dialog {
        open: open(),
        on_close: move |_| open.set(false),
        Dialog.Title { "确认操作" }
        Dialog.Content { "你确定要执行此操作吗？" }
        Dialog.Actions {
            Button { variant: "text", on_click: move |_| open.set(false), "取消" }
            Button { variant: "primary", on_click: move |_| { /* 执行 */ }, "确认" }
        }
    }
}
```

### 函数式用法（命令式）
```rust
let dialog = use_dialog();
let result = dialog
    .title("确认操作")
    .content("你确定要执行此操作吗？")
    .confirm_text("确认")
    .cancel_text("取消")
    .show()
    .await; // 返回 bool
if result { /* 执行 */ }
```

两种方式共享同一套状态管理和无障碍逻辑，用户可按场景选择。

---

## 10. 可扩展性

Ctrl 的 `primitives` 层完全公开，你可以用它们创建自己的专属组件库：

```rust
use ctrl::primitives::{ButtonBase, use_button_state};

pub fn MyFancyButton(props: MyFancyButtonProps) -> Element {
    let state = use_button_state();
    let class = if state.pressed { "fancy-pressed" } else { "fancy" };
    rsx! { ButtonBase { ..state, class, {props.children} } }
}
```

甚至可以把 Ctrl 的无样式组件与 Tailwind CSS、自定义样式方案结合，无任何 lock-in。

---

## 总结

Ctrl 是一个**以 Rust 类型系统为基石、以 Dioxus 响应式信号为驱动、行为与样式彻底分离**的现代组件库。  
它用统一且极简的 API 覆盖 40+ 日常组件，通过声明式/函数式双范式满足从原型到复杂动态场景的需求，让开发者真正感受到“掌控感”与“创作自由”。







你的 Ctrl 设计方案已经非常完整且富有前瞻性，下面从**架构深化、功能补全、性能与可靠性、开发体验**四个维度，补充一些可以进一步强化的点。

---

## 一、架构深化：让分层更彻底

### 1. 引入“行为层”与“展示层”的标准化契约
基元组件（Primitives）目前只描述了“无样式行为”，但并未显式定义它暴露给样式变体的接口。

**建议：** 为每个基元组件定义一个 `XxxState` 和 `XxxActions` trait/结构体，样式变体只依赖这个契约，而非具体实现。

```rust
// 行为层暴露的接口
pub struct ButtonState {
    pub pressed: bool,
    pub hovered: bool,
    pub focused: bool,
    pub disabled: bool,
    pub loading: bool,
}

pub trait ButtonActions {
    fn click(&self);
    fn focus(&self);
}

// 基元组件产生状态 + 动作
// 样式变体消费 ButtonState，并通过上下文获得 ButtonActions
```

这样用户可以完全替换展示层，甚至把状态接入自己写的动画引擎或辅助功能，而不必触碰行为逻辑。

### 2. 平台适配器的具体化
架构图里的 `Platform Adapters` 目前比较抽象。

**建议：** 定义一个 `Platform` trait，抽象输入事件、焦点管理、滚动行为等：

```rust
pub trait Platform {
    fn on_click(&self, element: ElementId, callback: Box<dyn Fn()>);
    fn focus(&self, element: ElementId);
    // ... 等等
}
```

桌面/Web/Mobile 分别实现此 trait，组件内部通过 `use_platform()` 获取当前平台适配器。这样当未来支持移动原生控件或 TUI 时，行为层代码完全不变。

### 3. 服务端渲染与 hydration 的一等支持
Dioxus 的 Fullstack 模式逐渐成熟，Ctrl 应当从第一天起就考虑 SSR。

**建议：**
- 所有组件必须是 **可序列化的状态**（用于水合时恢复）。`#[ctrl_props]` 可以生成 `Serialize/Deserialize`。
- 基元组件不应依赖 `window()` 或 DOM API，需通过 `Platform` trait 隔离，保证在服务端可安全运行。
- 提供 `CtrlApp` 组件，集成了 Dioxus 的 `Suspense`、`ErrorBoundary` 和资源预加载，让全栈场景开箱即用。

---

## 二、功能补全：让组件生态更丰富

### 4. 缺失的高频组件
目前 40+ 已相当全面，但实际开发中还有几个高频需求：

| 组件             | 说明                                                         |
| ---------------- | ------------------------------------------------------------ |
| `VirtualList`    | 虚拟滚动列表，处理万级数据渲染                               |
| `Combobox`       | 组合框（输入 + 下拉选择），Autocomplete 侧重自动补全，Combobox 允许自由输入并选择 |
| `ContextMenu`    | 右键菜单，桌面端几乎必备                                     |
| `CommandPalette` | 命令面板，Spotlight/Ctrl+K 模式                              |
| `Resizable`      | 可拖拽调整大小的面板/容器                                    |
| `InfiniteScroll` | 无限滚动容器                                                 |
| `OTPInput`       | 验证码输入框，每个字符独立格子                               |
| `SignaturePad`   | 签名板                                                       |
| `Calendar`       | 日历面板（DatePicker 内部会用到，但独立出来更灵活）          |

这些组件可以分批交付，但设计之初就预留好命名和 Props 结构，保持一致性。

### 5. 动画与过渡系统
目前的方案未提及动画。Dioxus 本身动画能力较弱，但 Ctrl 可以提供自己的解决方案。

**建议：** 提供 `Motion` 组件，包装任何元素并添加进出场动画：

```rust
rsx! {
    Motion { animation: Animation::FadeIn, duration: Duration::from_millis(200),
        div { "淡入内容" }
    }
}
```

内部基于 CSS transition/animation 或 Web Animations API（通过 Wasm 调用）。对于桌面端，可以退化为简单的定时器更新样式。这样 `Dialog`、`Toast`、`Tooltip` 的进出场可以统一用 `Motion` 实现，且用户可自定义。

### 6. 富文本编辑能力
很多内部工具需要简单富文本（如评论、笔记）。

**建议：** 提供一个 `Editor` 组件（基于 contenteditable 或独立引擎），至少支持加粗、斜体、链接、图片等。可以做成插件化，初期轻量，但接口预留扩展。

### 7. 国际化（i18n）内置支持
Ctrl 自己的组件（如 `DatePicker` 的月份、`Pagination` 的“上一页”）需要多语言。

**建议：** 引入一个轻量的 `CtrlLocale` 上下文，提供所有内置文本的翻译，用户可通过 `CtrlProvider` 覆盖。

```rust
rsx! {
    CtrlProvider { locale: Locale::zh_CN,
        DatePicker { ... }  // 自动显示中文
    }
}
```

同时，提供 `use_locale` 钩子，方便用户在业务组件中扩展。

---

## 三、性能与可靠性：发挥 Rust 极致优势

### 8. 组件级编译时代码优化
利用 Rust 的泛型和零成本抽象，让编译器为不同组件配置生成特化代码。

**建议：** `Button` 的 `variant` 如果是枚举，内部的样式计算可以在编译期就被优化为常量分支，避免运行时匹配开销。可以通过宏生成 match 语句并标记 `#[inline]`。

### 9. 内置性能分析工具
提供一个开发模式下的“性能面板”组件 `<CtrlPerf>`，自动追踪组件渲染次数、信号更新频率，并在界面上显示高亮重绘区域（类似 React DevTools Profiler）。

这能让用户可视化地理解 Dioxus 的响应式边界，优化自己的应用。

### 10. 可访问性自动审计
在开发模式下，组件应当向浏览器控制台输出可访问性警告。

**建议：** 利用 `#[ctrl_props]` 的宏，在 debug build 中检查必要的 ARIA 属性是否缺失（例如 `Dialog` 有没有 `aria-label`），并在运行时通过 `web_sys` 调用 axe-core 进行自动审计。

---

## 四、开发体验：让“零心智负担”更彻底

### 11. 智能布局生成器
大多数应用界面是常见布局的组合。提供几个“布局模板”组件，迅速搭建页面骨架：

```rust
rsx! {
    CtrlLayout::Sidebar {
        sidebar: rsx! { ... },
        header: rsx! { ... },
        content: rsx! { ... }
    }
}
```

内部使用 `Flex`、`Grid` 等原子组件实现，用户可随时替换。

### 12. 样式调试与即时主题编辑器
除交互式文档外，提供一个浏览器端的 **主题编辑器**，用户可以在线调整 Design Tokens，实时预览所有组件，然后一键导出主题配置（JSON 或 Rust 代码）。

### 13. 错误处理与边界
定义 `CtrlErrorBoundary` 组件，捕获渲染 panic（Rust 的 `catch_unwind`），并显示友好的错误界面，包含错误信息和“重置此组件”的按钮。在开发模式中，还可以直接显示栈回溯。

### 14. 服务端动态样式生成
对于桌面和移动端，可能需要更小的二进制体积，不想嵌入整个 CSS。

**建议：** 支持在 build 时通过 `dx` CLI 扫描代码中用到的组件和变体，提取最小化 CSS 子集（类似 Tailwind 的 JIT），甚至对于桌面端可以完全使用内联样式，无需 CSS 文件。

---

## 五、社区与可持续性

### 15. 组件市场与插件系统
设计一个**插槽式的组件注册机制**，让第三方可以发布 Ctrl 生态的扩展组件，并通过 Cargo features 引入。

```toml
ctrl = { version = "0.1", features = ["full", "community-charts"] }
```

提供指南文档，教用户如何按照 Ctrl 的契约开发一个符合规范的第三方组件，保持 API 一致性。

---

以上补充可以让 Ctrl 从一个“优秀组件库”进化为一个**完整的 UI 构建平台**，既保留了 Rust 的安全和性能基因，又提供了接近前端框架的开发体验。如果需要我可以针对任一细节点展开更具体的技术实现方案。









以下是将此前所有设计内容与补充建议深度融合后的**Ctrl 完整设计方案**，以一份连贯文档呈现。

---

## Ctrl：基于 Dioxus 的现代 UI 组件库设计方案

## 核心设计理念

**Ctrl = Control + Creativity**  
掌控复杂度，释放创造力。

- **类型即文档**：每一个属性、每一个回调都是强类型的，编译器帮你写文档。
- **信号原生**：组件状态与 Dioxus 的 `Signal` 体系无缝结合，没有额外的状态管理层。
- **分层架构**：行为（behavior）与外观（style）彻底解耦，用组合替代配置。
- **声明式优先，函数式补强**：99% 的场景用 RSX 标签，1% 的动态极端场景提供 Builder/函数式 API。
- **零锁状态**：利用 Rust 的所有权规则和 `Copy` 信号，告别全局可变状态的竞态问题。
- **跨平台一致体验**：同一套组件在 Web/Desktop/Mobile 上拥有统一的交互与视觉，同时允许平台级微调。
- **全栈优先**：从第一天起原生支持服务端渲染（SSR）与水合（hydration），无需额外适配。
- **渐进式能力**：从简单组件到复杂动画、国际化、富文本，能力随需求逐步解锁，但始终零心智负担。

---

## 架构总览

```
┌─────────────────────────────────────────────┐
│            Ctrl App / Theme / Locale          │  ← 全局 Provider：主题、国际化、平台适配
├─────────────────────────────────────────────┤
│          Composite Components                 │  ← 业务级组件（如 DataGrid, Form, Editor）
│   ┌───────────────────────────────────────┐  │
│   │      Styled Variants (预设样式)        │  │  ← 通过 `ctrl_style!` 宏生成的变体
│   └───────────────────────────────────────┘  │
│   ┌───────────────────────────────────────┐  │
│   │     Primitive Components              │  │  ← 无样式行为组件，只输出状态与动作契约
│   │   (基于 Dioxus Signals + XxxState)    │  │
│   └───────────────────────────────────────┘  │
│   ┌───────────────────────────────────────┐  │
│   │        Motion / Animation Layer       │  │  ← 统一进出场动画与过渡
│   └───────────────────────────────────────┘  │
├─────────────────────────────────────────────┤
│         Platform Trait (适配器抽象)           │  ← 事件、焦点、滚动、SSR 安全隔离
├─────────────────────────────────────────────┤
│  Web (Wasm) │ Desktop (WebView) │ Mobile │ SSR │
└─────────────────────────────────────────────┘
```

**核心原则：基元组件（Primitives）只负责行为、可访问性和状态，通过明确的 `XxxState` 与 `XxxActions` 契约对外暴露。**  
视觉层通过 **variant（变体）** 和 **全局主题** 注入，用户可以完全替换视觉实现而不破坏交互逻辑。  
动画与过渡通过独立的 `Motion` 层统一处理，组件内部通过消费状态实现动效。  
所有平台差异由 `Platform` trait 屏蔽，确保同一套组件可在浏览器、桌面 WebView、移动端、甚至服务端安全运行。

---

## 组件分类与全景图

Ctrl 提供 **50+ 组件**，按用途分为 7 大类，每类都包含基元组件和预设变体。

| 类别         | 组件列表                                                     |
| ------------ | ------------------------------------------------------------ |
| **布局**     | `Flex`, `Grid`, `Stack`, `Container`, `Splitter`, `AspectRatio`, `Resizable` |
| **表单**     | `Input`, `Textarea`, `Select`, `Checkbox`, `Radio`, `Switch`, `Slider`, `DatePicker`, `FileUpload`, `Autocomplete`, `Combobox`, `OTPInput` |
| **数据展示** | `Table`, `VirtualList`, `List`, `Card`, `Badge`, `Avatar`, `Tag`, `Progress`, `Skeleton`, `InfiniteScroll` |
| **反馈**     | `Dialog`, `Drawer`, `Popover`, `Tooltip`, `Toast`, `Alert`, `Modal`, `ContextMenu`, `CommandPalette` |
| **导航**     | `Breadcrumb`, `Menu`, `Tabs`, `Pagination`, `Stepper`, `Navbar` |
| **通用**     | `Button`, `IconButton`, `Link`, `Collapse`, `Divider`, `ScrollArea`, `SignaturePad` |
| **富文本**   | `Editor`（支持加粗、斜体、链接、图片等，初期基于 contenteditable，接口预留扩展） |

每个组件都具备：
- 完整的键盘导航（符合 WAI-ARIA）
- 焦点管理
- RTL 支持
- 跨平台事件统一（`on_click`、`on_key_down` 等在桌面端映射为系统事件）
- 动画进出场支持（通过 `Motion` 包装或组件内置 `transition` 属性）

---

## 统一的 API 风格：属性宏 + 结构体 Props

所有组件共享一套 API 范式，新用户学习一个组件即可举一反三。

### 属性声明
用 `#[ctrl_props]` 属性宏，在组件的 Props 结构体上定义：

```rust
#[ctrl_props]
pub struct ButtonProps<'a> {
    /// 按钮变体：filled, outlined, text, ghost
    #[props(default = "filled")]
    pub variant: ButtonVariant,
    /// 颜色主题
    pub color: Signal<Color>,
    /// 是否加载中
    #[props(default = false)]
    pub loading: bool,
    /// 点击事件
    pub on_click: EventHandler<'a, MouseEvent>,
    /// 子内容
    pub children: Element<'a>,
}
```

宏会自动生成 Builder，但**不强制**使用 Builder。你既可以用声明式 RSX 传参，也能用链式函数：

```rust
// 声明式
rsx! { Button { variant: "outlined", on_click: move |_| {}, "提交" } }

// 函数式（Builder）
Button::new()
    .variant(ButtonVariant::Outlined)
    .on_click(move |_| {})
    .children("提交")
    .render()
```

### 一致的事件处理
所有交互事件统一为 `EventHandler<T>`，支持 `async` 闭包，由内部运行时自动 spawn。

### 子组件组合
复合组件（如 `Table`）使用 slots 模式：
```rust
rsx! {
    Table {
        columns: ...,
        data: ...,
        Table.Header { ... }
        Table.Body { ... }
        Table.Footer { ... }
    }
}
```

---

## 高自由度：行为与样式彻底分离

### 无样式基元 (Headless Primitives)
`ctrl::primitives::Button` 只管理 `pressed`、`hover`、`focus` 等状态和 ARIA 属性，不产出任何 `class` 或 `style`。  
它通过结构化的 `ButtonState` 和 `ButtonActions` 暴露能力：

```rust
pub struct ButtonState {
    pub pressed: bool,
    pub hovered: bool,
    pub focused: bool,
    pub disabled: bool,
    pub loading: bool,
}

// 基元组件内部提供此状态，样式变体或用户代码消费它
```

用户完全掌控渲染：

```rust
use ctrl::primitives::Button as CtrlButton;

rsx! {
    CtrlButton {
        on_click: move |_| {},
        // 自定义渲染 children 为接收状态的函数
        children: |state: ButtonState| rsx! {
            div {
                class: if state.pressed { "my-pressed" } else { "my-normal" },
                "点我"
            }
        }
    }
}
```

这种方式被称作 **Render Prop**，给予无限样式自由度，同时状态契约让第三方可以无缝接入自定义动画或辅助功能。

### 样式变体 (Styled Variants)
Ctrl 提供 `ctrl::styled` 模块，使用 `ctrl_style!` 宏基于预设设计令牌生成美观组件：

```rust
use ctrl::styled::Button;

rsx! { Button { variant: "primary", "立刻开始" } }
```

生成的 Button 带有完整的主题 class，用户只需在全局引入主题 CSS 即可。

### 主题系统
主题基于 **Design Tokens**，通过 Dioxus 的 `provide_context` 注入：

```rust
use ctrl::Theme;

rsx! {
    Theme { color_scheme: ColorScheme::Dark, radius: 8.0,
        // 你的应用
    }
}
```

组件内部通过 `use_context::<Theme>()` 读取令牌，动态生成内联样式或 CSS 变量，因此可以**局部覆盖**主题：

```rust
rsx! {
    Theme { color_scheme: ColorScheme::Light,
        Button { variant: "primary", "浅色按钮" }
    }
}
```

### 平台适配器
所有平台相关能力抽象为 `Platform` trait：

```rust
pub trait Platform {
    fn on_click(&self, element: ElementId, callback: Box<dyn Fn()>);
    fn focus(&self, element: ElementId);
    fn measure_text(&self, text: &str) -> TextMetrics;
    // SSR 环境下提供空实现，保证组件不崩溃
}
```

桌面/Web/Mobile 分别实现此 trait，组件内部通过 `use_platform()` 获取，确保全栈场景（SSR）也能安全运行。

---

## 动画与过渡系统

Ctrl 提供 `Motion` 组件，统一处理元素的进出场动画和状态过渡，不再让开发者手写琐碎的 CSS。

```rust
rsx! {
    Motion { animation: Animation::FadeIn, duration: Duration::from_millis(200),
        div { "淡入内容" }
    }
}
```

内置动画类型：`FadeIn`, `FadeOut`, `SlideUp`, `ScaleIn` 等，并支持组合与自定义关键帧。  
`Dialog`、`Toast`、`Tooltip` 等组件内部已集成 `Motion`，用户通过 `transition` 属性即可切换动画，无需额外封装。

---

## 国际化（i18n）

Ctrl 自身所有内置文本（如 `DatePicker` 月份、`Pagination` “上一页”）均支持多语言。

```rust
rsx! {
    CtrlProvider { locale: Locale::zh_CN,
        DatePicker { ... }  // 自动显示中文
    }
}
```

提供 `use_locale` 钩子，用户可轻松扩展业务翻译。  
`CtrlProvider` 同时整合主题、国际化、平台适配等全局配置，实现一个入口控制所有行为。

---

## Rust 特性深度应用

### 零成本抽象的类型安全
- **枚举约束属性**：`ButtonVariant`、`ColorScheme`、`Size` 等全部是枚举，不会出现字符串拼写错误。
- **编译时样式校验**：`ctrl_style!` 宏在编译期检查变体组合是否合法。
- **编译时代码特化**：按钮的 `variant` 枚举在内部通过宏生成 `match` 并标记 `#[inline]`，将样式计算优化为常量分支，消除运行时匹配开销。
- **Ownership 避免全局状态**：局部状态用 `use_signal`，跨组件通信用 `Signal<T>` 配合 `Copy` 传递，无需 `Rc<RefCell<>>`。

### 并发与异步
利用 Rust 的 `async`，Ctrl 的 `Toast`、`Dialog` 等可以通过命令式函数调用：

```rust
// 声明式：直接写在 RSX 中
rsx! { Toast { id: "toast1", message: "保存成功" } }

// 函数式：在事件处理中动态弹出
let toasts = use_toast();
toasts.show("保存成功", ToastVariant::Success, Duration::from_secs(3)).await;
```

内部使用 `use_coroutine` 管理异步状态，不阻塞 UI。

### 宏简化样板代码
- `#[ctrl_props]` 生成 Props、Builder 和默认实现，同时自动实现 `Serialize/Deserialize` 以支持 SSR。
- `ctrl_style!` 批量生成主题变体组件。
- `ctrl_icons!` 安全引用图标集，编译时检查图标名称。

---

## 性能与可靠性

### 内置性能分析工具
开发模式下提供 `<CtrlPerf>` 组件，自动追踪组件渲染次数、信号更新频率，高亮重绘区域（类似 React DevTools Profiler），帮助可视化调优。

### 可访问性自动审计
在 debug build 中，组件自动检查必要的 ARIA 属性（例如 `Dialog` 是否有 `aria-label`），并向控制台输出警告。未来可集成 axe-core 进行完整审计。

### 错误边界
`CtrlErrorBoundary` 组件使用 Rust 的 `catch_unwind` 捕获渲染 panic，展示友好界面并允许重置，防止整个应用白屏。

---

## 美观与一致性：Ctrl Design System

### 设计原则
- **清晰**：基于 4px 网格，视觉层级明确
- **灵活**：支持 3 级圆角、6 种阴影、完整暗黑模式
- **可访问**：色彩对比度满足 WCAG AA 标准

### 内置预设
Ctrl 内置两套完整主题：**Ocean**（沉稳科技蓝）与 **Forest**（自然护眼绿），可通过一行配置切换。

### 图标库
与 `dioxus-free-icons` 深度集成，同时提供 200+ 自定义图标，使用 `Icon` 组件统一调用。

### 即时主题编辑器
提供浏览器端的可视化主题编辑器，在线调整 Design Tokens，实时预览所有组件，一键导出配置（JSON 或 Rust 代码），极大降低设计定制门槛。

---

## 新用户零心智负担上手

1. **一行依赖**  
   `Cargo.toml` 添加 `ctrl = { version = "0.1", features = ["full"] }`

2. **脚手架模板**  
   `dx new my-app --template ctrl`  
   模板自动包含 `CtrlProvider`、主题、错误边界等最佳实践布局。

3. **即时预览**  
   在 `main.rs` 中写入：
   ```rust
   use ctrl::prelude::*;
   fn app() -> Element {
       rsx! {
           CtrlProvider {
               Theme { color_scheme: ColorScheme::System,
                   Button { variant: "primary", "Hello Ctrl" }
               }
           }
       }
   }
   ```
   保存即热更新。

4. **智能布局生成器**  
   提供 `CtrlLayout::Sidebar`、`CtrlLayout::HeaderContent` 等模板组件，迅速搭建页面骨架。

5. **智能感知**  
   所有组件均配备完整的文档注释，编辑器悬停即显使用示例、属性说明和可访问性提示。

6. **交互式文档**  
   官网提供每个组件的实时代码沙箱，可在线调整属性并查看效果。

---

## 声明式与函数式双重用法（示例）

以 `Dialog` 为例：

### 声明式用法
```rust
let mut open = use_signal(|| false);
rsx! {
    Button { on_click: move |_| open.set(true), "打开对话框" }
    Dialog {
        open: open(),
        on_close: move |_| open.set(false),
        transition: Animation::ScaleIn,
        Dialog.Title { "确认操作" }
        Dialog.Content { "你确定要执行此操作吗？" }
        Dialog.Actions {
            Button { variant: "text", on_click: move |_| open.set(false), "取消" }
            Button { variant: "primary", on_click: move |_| { /* 执行 */ }, "确认" }
        }
    }
}
```

### 函数式用法（命令式）
```rust
let dialog = use_dialog();
let result = dialog
    .title("确认操作")
    .content("你确定要执行此操作吗？")
    .confirm_text("确认")
    .cancel_text("取消")
    .show()
    .await; // 返回 bool
if result { /* 执行 */ }
```

两种方式共享同一套状态管理和无障碍逻辑，用户可按场景选择。

---

## 开发者工具与体验

- **服务端样式优化**：`dx build` 时扫描用到的组件和变体，自动提取最小化 CSS 子集（类似 Tailwind JIT），桌面端可完全使用内联样式，去掉 CSS 文件。
- **CtrlPerf 面板**：实时性能监控。
- **可访问性审计**：控制台警告。
- **错误边界**：自动捕获 panic 并提供重置选项。

---

## 可扩展性与社区生态

### 无锁定复用
Ctrl 的 `primitives` 层完全公开，你可以用它们创建自己的专属组件库：

```rust
use ctrl::primitives::{ButtonBase, use_button_state};

pub fn MyFancyButton(props: MyFancyButtonProps) -> Element {
    let state = use_button_state();
    let class = if state.pressed { "fancy-pressed" } else { "fancy" };
    rsx! { ButtonBase { ..state, class, {props.children} } }
}
```

甚至可以把 Ctrl 的无样式组件与 Tailwind CSS、自定义样式方案结合，无任何 lock-in。

### 组件市场与插件系统
设计统一的组件注册机制，第三方可通过 Cargo features 发布 Ctrl 生态扩展：

```toml
ctrl = { version = "0.1", features = ["full", "community-charts"] }
```

配合开发指南，让外部组件保持与官方一致的 API 风格和品质。

---

## 总结

Ctrl 是一个**以 Rust 类型系统为基石、以 Dioxus 响应式信号为驱动、行为与样式彻底分离、自带动画、国际化与性能分析**的现代跨平台 UI 组件库。  
它用统一且极简的 API 覆盖 50+ 日常组件，通过声明式/函数式双范式、无样式基元与预设变体并存、以及完善的全栈支持，让开发者真正感受到“掌控感”与“创作自由”——从原型到产品，从一个按钮到完整设计系统，Ctrl 始终与你同频。

















下面是将我们之前所有讨论整合与深化的**Ctrl 详细设计方案**，涵盖基础架构、组件系统、API 设计、Rust 特性深度应用、开发者体验、可扩展性以及最新的先进架构构想。

---

## Ctrl：基于 Dioxus 的现代 UI 组件库详细设计

## 一、设计哲学与核心原则

**Ctrl = Control + Creativity**  
Ctrl 不是一个简单的组件集合，而是一套**UI 构建平台**。它的目标是让开发者用最少的代码、最少的决策负担，构建出高性能、高可访问性、跨平台一致的应用程序，同时保留对视觉和行为的完全控制权。

### 1.1 核心原则

- **类型即文档**：所有组件属性均为强类型，编译器承担文档和校验职责。不存在运行时因拼写错误或非法值引起的白屏。
- **信号原生，无额外状态层**：Ctrl 直接使用 Dioxus 的 `Signal`、`use_signal`、`use_context` 等响应式原语，不引入第三方状态管理库。组件状态与 Dioxus 的更新机制无缝融合。
- **行为与外观彻底分离**：每个组件分为“无样式基元（Headless Primitive）”和“样式变体（Styled Variant）”两层。基元只负责状态管理、键盘导航、ARIA 属性、事件协调；样式变体则负责视觉呈现。
- **声明式优先，函数式补强**：99% 的日常开发使用 RSX 标签；对于动态弹窗、通知等命令式强需求，提供同构的 Builder/函数式 API。
- **零锁状态**：利用 Rust 的所有权与 `Signal<T>` 的 `Copy` 语义，共享状态可以安全且低成本地传递，无需 `Rc<RefCell<>>` 或互斥锁。
- **跨平台一致，本地微调**：同一套组件在 Web（Wasm）、桌面（WebView）、移动端（WebView）上提供统一的交互与视觉，同时允许通过平台适配器调整细微差异。
- **全栈优先**：从设计第一天起就原生支持服务端渲染（SSR）和水合（hydration），所有组件状态均可序列化/反序列化。

---

## 二、架构总览

Ctrl 采用严格的**分层架构**，每一层职责清晰，上层依赖下层，而下层绝不反向依赖上层。

```
┌─────────────────────────────────────────────────────────────┐
│                 CtrlProvider (主题、国际化、平台)              │
├─────────────────────────────────────────────────────────────┤
│   Composite Components (DataGrid, Form, Editor, ...)         │
├─────────────────────────────────────────────────────────────┤
│   Styled Variants (通过 ctrl_style! 生成，提供预设外观)        │
├─────────────────────────────────────────────────────────────┤
│   Headless Primitives (行为层，输出 State + Actions)          │
│   - 基于 Dioxus Signals                                     │
│   - 提供 XxxState 结构体与 XxxActions 接口                  │
├─────────────────────────────────────────────────────────────┤
│   Animation & Motion Layer (统一进出场与过渡动画)             │
├─────────────────────────────────────────────────────────────┤
│   Platform Trait (抽象平台差异：事件、焦点、滚动、SSR 安全)    │
├─────────────────────────────────────────────────────────────┤
│   Web (Wasm) / Desktop (WebView) / Mobile / SSR              │
└─────────────────────────────────────────────────────────────┘
```

**分层要点**：
- **Primitives** 只产出 `State` 和 `Actions`，没有任何 DOM 或样式假设。
- **Styled Variants** 消费 `State`，并根据全局 `Theme` 渲染出漂亮的元素。
- **Composite Components** 由 Primitive 和 Styled 组合而成，提供开箱即用的业务级功能。
- **Motion** 层可独立包装任何元素，实现动画效果。
- **Platform Trait** 保证同一套代码可在不同平台甚至服务端安全运行。

---

## 三、组件全景图（50+ 组件）

Ctrl 提供 7 大类、50 多个高质量组件，每个都具备完整的键盘导航、焦点管理、RTL 支持与动画能力。

| 类别         | 组件                                                         |
| ------------ | ------------------------------------------------------------ |
| **布局**     | `Flex`, `Grid`, `Stack`, `Container`, `Splitter`, `AspectRatio`, `Resizable` |
| **表单**     | `Input`, `Textarea`, `Select`, `Checkbox`, `Radio`, `Switch`, `Slider`, `DatePicker`, `FileUpload`, `Autocomplete`, `Combobox`, `OTPInput` |
| **数据展示** | `Table`, `VirtualList`, `List`, `Card`, `Badge`, `Avatar`, `Tag`, `Progress`, `Skeleton`, `InfiniteScroll` |
| **反馈**     | `Dialog`, `Drawer`, `Popover`, `Tooltip`, `Toast`, `Alert`, `Modal`, `ContextMenu`, `CommandPalette` |
| **导航**     | `Breadcrumb`, `Menu`, `Tabs`, `Pagination`, `Stepper`, `Navbar` |
| **通用**     | `Button`, `IconButton`, `Link`, `Collapse`, `Divider`, `ScrollArea`, `SignaturePad` |
| **富文本**   | `Editor`（可扩展，初期支持加粗/斜体/链接/图片）              |

每个组件的设计都遵循统一契约：**Props 结构体 + `#[ctrl_props]` 宏 → 声明式与函数式双 API**。

---

## 四、统一的 API 设计

### 4.1 属性宏与 Props 结构体

所有组件通过 `#[ctrl_props]` 宏定义属性，自动生成 Builder 与文档。

```rust
#[ctrl_props]
pub struct ButtonProps<'a> {
    /// 变体：filled, outlined, text, ghost
    #[props(default = "filled")]
    pub variant: ButtonVariant,
    /// 颜色
    pub color: Signal<Color>,
    /// 加载中
    #[props(default = false)]
    pub loading: bool,
    /// 点击事件
    pub on_click: EventHandler<'a, MouseEvent>,
    /// 内容
    pub children: Element<'a>,
}
```

### 4.2 蛇形命名规范

Ctrl 组件事件统一采用 **蛇形命名（snake_case）**，如 `on_click`、`on_change`、`on_key_down`，与 Rust 生态、Dioxus 自定义组件惯例完全一致，同时与原生 HTML 标签的全小写事件形成清晰界限。

### 4.3 双范式：声明式与函数式

**声明式**（默认推荐）：
```rust
rsx! {
    Button { variant: "outlined", on_click: move |_| {}, "提交" }
}
```

**函数式 / Builder**（动态场景）：
```rust
Button::new()
    .variant(ButtonVariant::Outlined)
    .on_click(move |_| {})
    .children("提交")
    .render()
```

两者共享同一个底层状态与行为，性能与无障碍无差异。

### 4.4 事件处理一致性

所有交互回调均为 `EventHandler<T>`，自动支持 `async` 闭包，由 Dioxus 运行时管理调度。

### 4.5 子组件组合（Slots）

复合组件通过模块化子组件组装：

```rust
rsx! {
    Table {
        columns: ...,
        data: ...,
        Table.Header { ... }
        Table.Body { ... }
        Table.Footer { ... }
    }
}
```

---

## 五、行为与样式彻底分离

### 5.1 无样式基元（Headless Primitives）

基元组件只管理状态和可访问性，并通过 **结构化契约** 暴露信息：

```rust
pub struct ButtonState {
    pub pressed: bool,
    pub hovered: bool,
    pub focused: bool,
    pub disabled: bool,
    pub loading: bool,
}

// 基元组件内部创建状态，并允许消费者以 Render Prop 模式使用
rsx! {
    CtrlButton {
        on_click: move |_| {},
        children: |state: ButtonState| rsx! {
            div {
                class: if state.pressed { "pressed" } else { "normal" },
                "点我"
            }
        }
    }
}
```

这种模式赋予开发者**无限的样式自由**，同时保留完整的行为能力。

### 5.2 样式变体（Styled Variants）

基于 `ctrl_style!` 宏生成预设外观组件：

```rust
use ctrl::styled::Button;
rsx! { Button { variant: "primary", "开始" } }
```

### 5.3 主题系统

使用 Design Tokens 描述所有视觉属性，通过 `provide_context` 注入：

```rust
rsx! {
    Theme { color_scheme: ColorScheme::Dark, radius: 8.0,
        // 应用
    }
}
```

支持局部覆盖：同一个页面可以并存多个主题作用域。

### 5.4 平台适配器（Platform Trait）

所有平台特定逻辑抽象为 trait：

```rust
pub trait Platform {
    fn on_click(&self, element: ElementId, cb: Box<dyn Fn()>);
    fn focus(&self, element: ElementId);
    fn measure_text(&self, text: &str) -> TextMetrics;
    // SSR 实现为空操作，确保服务端不崩溃
}
```

组件通过 `use_platform()` 获取适配器，完全隔离平台差异。

---

## 六、动画与过渡系统

Ctrl 提供 `Motion` 组件统一处理动画：

```rust
rsx! {
    Motion { animation: Animation::FadeIn, duration: Duration::from_millis(200),
        div { "淡入内容" }
    }
}
```

内置动画类型：`FadeIn`, `SlideUp`, `ScaleIn` 等，支持自定义关键帧。`Dialog`, `Toast` 等组件已内置动画支持，可通过 `transition` 属性切换。

---

## 七、国际化（i18n）

Ctrl 自身的内置文本支持多语言，通过 `CtrlProvider` 注入语言环境：

```rust
rsx! {
    CtrlProvider { locale: Locale::zh_CN,
        DatePicker { ... }  // 月份、按钮自动显示中文
    }
}
```

提供 `use_locale` 钩子供业务扩展，`CtrlProvider` 同时统一主题、国际化与平台配置。

---

## 八、深度应用 Rust 特性

### 8.1 类型安全与编译时优化

- 所有枚举（`ButtonVariant`, `ColorScheme`, `Size` 等）避免字符串错误。
- `ctrl_style!` 编译期检查变体组合合法性。
- 利用泛型和 `#[inline]` 将样式计算优化为常量分支，消除运行时匹配。

### 8.2 异步与并发

命令式调用（如 `Toast`、`Dialog`）基于 `use_coroutine` 实现真正的异步等待：

```rust
let toasts = use_toast();
toasts.show("保存成功", ToastVariant::Success, Duration::from_secs(3)).await;
```

### 8.3 宏体系

- `#[ctrl_props]`：生成 Props、Builder、Serialize/Deserialize。
- `ctrl_style!`：批量生成主题变体。
- `ctrl_icons!`：编译时校验图标名。

---

## 九、性能与可靠性

### 9.1 CtrlPerf 调试面板

开发模式下自动追踪渲染次数、信号更新频率，高亮重绘区域，帮助定位性能瓶颈。

### 9.2 可访问性自动审计

在 debug build 中，组件自动检查必要的 ARIA 属性，并向控制台输出警告。未来将集成 axe-core 进行完整审计。

### 9.3 错误边界（CtrlErrorBoundary）

使用 `catch_unwind` 捕获组件 panic，显示友好回退界面，并支持“重置此组件”。

---

## 十、设计系统与美观性

- **4px 网格**、**3 级圆角**、**6 级阴影**、完整暗黑模式。
- 内置 **Ocean**（科技蓝）和 **Forest**（护眼绿）两套完整主题。
- 与 `dioxus-free-icons` 深度集成，额外提供 200+ 自定义图标。
- **即时主题编辑器**：浏览器端可视化调整 Design Tokens，实时预览并导出配置。

---

## 十一、开发者体验至上

### 11.1 快速起步

```toml
# Cargo.toml
ctrl = { version = "0.1", features = ["full"] }
```

```bash
dx new my-app --template ctrl
```

模板已包含 `CtrlProvider`、主题、错误边界等最佳实践。

### 11.2 智能布局模板

```rust
rsx! {
    CtrlLayout::Sidebar {
        sidebar: rsx! { ... },
        header: rsx! { ... },
        content: rsx! { ... }
    }
}
```

### 11.3 交互式文档

每个组件配备实时代码沙箱，可在线调参查看效果；编辑器悬停即显示完整文档与示例。

---

## 十二、可扩展性与生态

### 12.1 基于 Primitive 的完全自定义

开发者可直接使用行为基元构建专属组件库：

```rust
use ctrl::primitives::{ButtonBase, use_button_state};

pub fn MyFancyButton(props: MyFancyButtonProps) -> Element {
    let state = use_button_state();
    let class = if state.pressed { "fancy-pressed" } else { "fancy" };
    rsx! { ButtonBase { ..state, class, {props.children} } }
}
```

无锁定：可与 Tailwind CSS 或任意样式方案共存。

### 12.2 组件市场与插件系统

第三方可通过 Cargo features 发布扩展：

```toml
ctrl = { features = ["full", "community-charts"] }
```

配合官方开发指南，保持生态一致性。

---

## 十三、先进架构设计（前沿特性）

除了上述扎实的基础，Ctrl 还引入了一系列**面向未来的先进架构**，充分利用 Rust 的编译时能力和 Dioxus 的响应式模型。

### 13.1 编译时依赖追踪与细粒度无效化

`#[ctrl_props]` 宏会分析组件内对 `Signal` 的访问路径，生成“依赖掩码”。当信号更新时，**仅标记实际依赖该字段的节点为脏**，跳过所有不相关子树。这达到了手工细粒度更新的性能，却保留了声明式的简洁。

### 13.2 基于 Trait 的组件协议（View Protocol）

定义 `CtrlView` trait：

```rust
pub trait CtrlView {
    fn build(self) -> Element;
}
```

任何实现了 `CtrlView` 的类型都可以直接在 `rsx!` 中使用。开发者可以让自己的数据结构**直接成为视图组件**，彻底消除胶水代码。

```rust
struct User { name: String, age: u8 }
impl CtrlView for User {
    fn build(self) -> Element {
        rsx! { div { "{self.name} ({self.age})" } }
    }
}
// 使用：
rsx! { User { name: "Alice", age: 30 } }
```

### 13.3 状态图驱动的交互组件

复杂组件内部采用**有限状态机（FSM）**管理状态转换，避免非法状态和混乱的条件分支。FSM 利用 Rust 枚举和 `use_machine` 钩子实现，状态转换自动触发副作用（如焦点管理、动画启动）。

```rust
enum DialogState { Closed, Opening, Open, Closing }
enum DialogEvent { Open, Close, AnimationEnd }
```

### 13.4 类型安全的 CSS-in-Rust 与零运行时样式

`ctrl_style!` 宏支持在 Rust 代码中书写样式：

```rust
ctrl_style! {
    my_card {
        padding: 16px,
        background: token("surface"),
        border_radius: token("radius_md"),
        hover { shadow: token("shadow_md") }
    }
}
```

编译时生成唯一类名和最小化静态 CSS，完全不消耗运行时 CPU，且样式属性受主题令牌类型约束，杜绝错误。

### 13.5 可恢复状态与持久化

提供 `Persist` 组件和 `use_persisted_signal` 钩子，自动将关键 UI 状态序列化到 localStorage（Web）、文件系统（桌面）或内存（SSR）。应用重启后可恢复到上次界面状态，无缝支持 SSR 水合与会话保持。

### 13.6 跨平台布局引擎与物理动画

Ctrl 可选地使用 Rust 布局引擎（如 Taffy）进行独立于 CSS 的布局计算，确保桌面/移动端像素级一致。结合 Spring 物理动画，实现原生级的动态布局转换。

### 13.7 可组合的副作用系统（Effect System）

增强的 `use_query` 钩子提供 SWR、缓存、乐观更新、请求去重等高级数据同步能力；配合 `use_transition` 标记非紧急更新，保证高频数据变更下 UI 始终流畅。

### 13.8 无障碍声明式生成

通过 `#[ctrl_a11y]` 宏声明组件的角色和属性映射，Ctrl 在编译期和运行时自动生成正确的 ARIA，并能在 debug 模式模拟屏幕阅读器输出，实现“零负担”无障碍。

### 13.9 微前端与 WASM 组件沙箱

Ctrl 支持动态加载第三方编译好的 WASM 模块作为组件，通过受限的信号上下文通信，天然沙箱隔离。这为企业级平台和插件市场提供了无限扩展空间。

### 13.10 容器查询与作用域主题

组件可通过 `use_container_query` 响应自身尺寸变化，自动切换变体（例如按钮在小容器中隐藏文字）；结合作用域 `Theme`，同一页面可共存多个视觉风格，为低代码设计器奠定基础。

---

## 十四、总结

Ctrl 不仅仅是一个 UI 组件库，它是一套**完整的 UI 工程体系**：

- 用 Rust 的类型系统、所有权和宏系统，将性能、安全、开发体验推至极致；
- 用 Dioxus 的响应式信号，实现声明式 UI 的极简表达；
- 用 Headless + Styled 分层架构，赋予开发者完全的设计自由；
- 用状态机、编译时依赖追踪、零运行时样式等先进技术，探索 Rust GUI 的边界。

Ctrl 让开发者在每一个细节上都感受到 **“控制力”与“创造力”** 的完美平衡。从单按钮到企业级设计系统，Ctrl 都是你最可靠的伙伴。





















## ==组件预览==

在 Ctrl 已有的 **50+ 组件** 基础上，我们进行大幅度扩展，目标是将组件总数提升至 **120+**，覆盖更多业务场景、复杂交互与视觉需求，同时坚守 Ctrl 的核心架构原则：**行为与样式分离、类型安全、声明式与函数式双 API、跨平台统一**。

---

## 组件全景图（扩展版）

### 分类总览

| 分类                              | 组件数量 | 定位                    |
| --------------------------------- | -------- | ----------------------- |
| 布局 (Layout)                     | 10       | 结构化页面与空间分布    |
| 表单 (Form)                       | 16       | 数据输入与选择          |
| 数据展示 (Data Display)           | 16       | 信息呈现与数据可视化    |
| 反馈 (Feedback)                   | 11       | 用户操作响应与状态提示  |
| 导航 (Navigation)                 | 11       | 页面跳转与内容切换      |
| 通用 (General)                    | 13       | 基础交互元素            |
| 拖拽 (Drag & Drop)                | 6        | 排序、放置与文件拖拽    |
| 图表 (Charts)                     | 8        | 数据图形化展示          |
| 虚拟化 (Virtualization)           | 4        | 大规模列表/表格性能优化 |
| 媒体 (Media)                      | 4        | 图像、视频、音频嵌入    |
| 覆盖层与工具 (Overlays & Utility) | 8        | 弹出层、提示与辅助      |
| 页面模板与结构 (Page Templates)   | 8        | 开箱即用的常见页面骨架  |
| 动画与过渡 (Animation)            | 5        | 更精细的动效控制        |
| **总计**                          | **120+** |                         |

---

## 一、布局（10 个）

`Flex`, `Grid`, `Stack`, `Container`, `Splitter`, `AspectRatio`, `Resizable`, `Masonry`, `Wrap`, `Spacer`

新增：`Masonry`（瀑布流布局）、`Wrap`（自动换行布局）、`Spacer`（灵活占位）。

---

## 二、表单（16 个）

`Input`, `Textarea`, `Select`, `Checkbox`, `Radio`, `Switch`, `Slider`, `DatePicker`, `TimePicker`, `FileUpload`, `Autocomplete`, `Combobox`, `OTPInput`, `ColorPicker`, `Rating`, `Transfer`

新增：`TimePicker`（时间选择）、`ColorPicker`（取色器）、`Rating`（星级评分）、`Transfer`（穿梭框，用于多选数据移动）。

---

## 三、数据展示（16 个）

`Table`, `VirtualList`, `List`, `Card`, `Badge`, `Avatar`, `Tag`, `Progress`, `Skeleton`, `InfiniteScroll`, `Timeline`, `Tree`, `Statistic`, `DescriptionList`, `Carousel`, `Empty`

新增：`Timeline`（时间轴）、`Tree`（树形控件）、`Statistic`（统计数值展示）、`DescriptionList`（描述列表）、`Carousel`（走马灯）、`Empty`（空状态占位）。

---

## 四、反馈（11 个）

`Dialog`, `Drawer`, `Popover`, `Tooltip`, `Toast`, `Alert`, `Modal`, `ContextMenu`, `CommandPalette`, `Notification`, `Result`

新增：`Notification`（系统通知中心，支持聚合与操作）、`Result`（结果页，用于成功/失败/等待状态）。

---

## 五、导航（11 个）

`Breadcrumb`, `Menu`, `Tabs`, `Pagination`, `Stepper`, `Navbar`, `Sidebar`, `Anchor`, `BackTop`, `Dropdown`, `Affix`

新增：`Sidebar`（可折叠侧边导航）、`Anchor`（锚点滚动监听）、`BackTop`（返回顶部）、`Dropdown`（下拉菜单）、`Affix`（固钉，元素固定在视口某位置）。

---

## 六、通用（13 个）

`Button`, `IconButton`, `Link`, `Collapse`, `Divider`, `ScrollArea`, `SignaturePad`, `Chip`, `Code`, `KeyboardKey`, `Spoiler`, `Watermark`, `CopyToClipboard`

新增：`Chip`（紧凑型标签）、`Code`（代码块高亮）、`KeyboardKey`（键盘按键展示）、`Spoiler`（隐藏/揭示内容）、`Watermark`（水印）、`CopyToClipboard`（一键复制）。

---

## 七、拖拽（6 个）—— **全新分类**

`DragDrop`, `SortableList`, `ResizeHandle`, `FileDropZone`, `DragHandle`, `TransferList`

说明：提供底层拖拽基元，与表单/数据展示组件组合使用。例如 `Transfer` 组件内部使用 `TransferList` + `DragDrop` 实现。

---

## 八、图表（8 个）—— **全新分类**

`LineChart`, `BarChart`, `PieChart`, `AreaChart`, `ScatterChart`, `Heatmap`, `Gauge`, `Sparkline`

说明：基于 Canvas 或 SVG 的高性能图表，`Sparkline` 适合内联微型趋势图。所有图表组件都是 Headless + Styled 模式，数据通过信号驱动。

---

## 九、虚拟化（4 个）—— **全新分类**

`VirtualList`, `VirtualGrid`, `VirtualTable`, `VirtualTree`

说明：提供行、网格、树形的大数据量虚拟滚动。`VirtualList` 和 `VirtualTable` 是对应展示组件的虚拟化版本，确保 10 万+ 条目仍流畅。

---

## 十、媒体（4 个）—— **全新分类**

`Image`, `Video`, `Audio`, `Icon`

说明：`Image` 支持懒加载、占位符与错误回退；`Video` / `Audio` 封装播放控件与事件；`Icon` 统一图标访问。

---

## 十一、覆盖层与工具（8 个）—— **全新分类**

`Popconfirm`, `Tour`, `Spotlight`, `FocusTrap`, `Portal`, `VisuallyHidden`, `KeyboardShortcut`, `Ripple`

说明：`Popconfirm`（气泡确认框）、`Tour`（分步引导）、`Spotlight`（聚焦高亮）、`FocusTrap`（焦点锁定）、`Portal`（传送门，将子节点渲染到指定 DOM 节点）、`VisuallyHidden`（视觉隐藏但可访问）、`KeyboardShortcut`（全局快捷键监听）、`Ripple`（点击波纹效果基元）。

---

## 十二、页面模板与结构（8 个）—— **全新分类**

`PageLayout`, `DashboardLayout`, `AuthLayout`, `LandingPage`, `SettingsLayout`, `Wizard`, `Shell`, `Blank`

说明：这些不是真正的“组件”，而是预组合好的布局骨架，帮助用户快速搭建应用框架。用户只需填充内容区域即可。

---

## 十三、动画与过渡（5 个）

`Motion`, `Transition`, `AnimatePresence`, `Stagger`, `LazyMotion`

新增：`Transition`（进入/离开自动动画）、`AnimatePresence`（元素移除时保留动画）、`Stagger`（交错动画容器）、`LazyMotion`（按需加载动画定义以减小编译体积）。

---

## 扩展后的设计保证

- **统一的 API**：所有新组件依然使用 `#[ctrl_props]` 宏定义，支持声明式和函数式用法，事件采用蛇形命名。
- **行为与样式分离**：每个新组件都提供 Headless 基元版本（例如 `Tree` 提供 `TreeBase`，只处理展开/折叠/选中/键盘导航，不含样式）。开发者可以完全覆盖渲染。
- **开箱即用的 Styled 变体**：通过 `ctrl_style!` 提供预设外观，遵循 Ctrl Design System（Ocean / Forest 主题）。
- **高度可组合**：例如 `Transfer` 组件内部由 `Input`, `List`, `Checkbox`, `DragDrop` 组合而成，但作为单个组件暴露简单接口。
- **跨平台与无障碍**：所有组件遵循 WAI-ARIA，支持键盘操作、屏幕阅读器、RTL，并通过 `Platform` trait 适配多端。

---

Ctrl 组件库现已涵盖 **120+ 组件**，从基础按钮到复杂图表、拖拽、虚拟化、页面模板一应俱全，真正实现“用 Rust 构建任何界面”的目标。若需深入某个分类或具体组件的 API 设计，我可以进一步展开。













## ==支持的组件==



以下是 **Ctrl 组件库全部 120+ 组件的详细说明**，按照功能分类逐一展开。每个组件均遵循 Ctrl 的统一设计哲学：行为与样式分离、类型安全、声明式/函数式双 API、全平台一致且无障碍友好。

---

## 一、布局（10 个）

### 1. Flex
弹性布局容器，提供方向、对齐、间距、换行等控制。基于平台布局引擎（Web 降级为 CSS Flex），支持响应式调整。  
**主要 Props**：`direction`，`align`，`justify`，`gap`，`wrap`，`children`  
**场景**：几乎所有界面结构的微观排列。

### 2. Grid
二维网格布局，支持定义行、列模板与区域命名。结合子组件的 `grid_area` 可实现复杂排版。  
**主要 Props**：`columns`，`rows`，`gap`，`areas`，`auto_flow`，`children`  
**场景**：仪表盘、卡片列表、表单排列。

### 3. Stack
层叠布局，子元素在 Z 轴上堆叠，配合 `z_index` 控制顺序。常用于头像重叠、卡片覆层。  
**主要 Props**：`anchor`（对齐锚点），`spacing`（偏移量），`children`  
**场景**：悬浮按钮组、标签叠加、装饰性重叠。

### 4. Container
带最大宽度和自动水平居中的基础容器。可内嵌其他布局组件。  
**主要 Props**：`max_width`，`padding`，`centered`，`children`  
**场景**：页面内容区域约束、阅读宽度优化。

### 5. Splitter
可拖拽分隔条，用于动态调整左右或上下两个面板尺寸。支持最小/最大尺寸限制。  
**主要 Props**：`direction`，`default_ratio`，`min_size`，`max_size`，`on_resize`  
**场景**：代码编辑器、文件管理器、双栏布局。

### 6. AspectRatio
固定宽高比的容器，内容自动缩放填充。  
**主要 Props**：`ratio`（如 16/9），`children`  
**场景**：视频播放器占位、图片预览保持比例。

### 7. Resizable
可调整大小的容器，用户可拖拽边缘或角落改变尺寸。常用于图片裁剪、自由面板。  
**主要 Props**：`default_width`，`default_height`，`min_width`，`on_resize`，`handle`  
**场景**：自定义工作区、可调面板。

### 8. Masonry
瀑布流布局，自动根据列数和元素高度排列项目，视觉紧凑优美。  
**主要 Props**：`columns`，`gap`，`items`（或 `children`）  
**场景**：图片画廊、灵感墙、商品展示。

### 9. Wrap
按行排列子元素，空间不足时自动换行。类似 Flex Wrap 但提供更简单的抽象。  
**主要 Props**：`spacing`，`children`  
**场景**：标签列表、多选过滤器、芯片组。

### 10. Spacer
占用剩余空间或固定尺寸的透明间隔。方便快速调节间距。  
**主要 Props**：`width`，`height`，`flex`（弹性比例）  
**场景**：导航栏左右对齐、表单按钮间距。

---

## 二、表单（16 个）

### 1. Input
基础文本输入框，支持多种类型（文本、密码、数字等）。内置清空按钮、前后缀、可自定义渲染。  
**主要 Props**：`value`，`on_change`，`placeholder`，`disabled`，`readonly`，`prefix`，`suffix`  
**场景**：几乎所有数据输入。

### 2. Textarea
多行文本输入区域，支持自动高度、最大行数限制、字数统计。  
**主要 Props**：`value`，`on_change`，`rows`，`max_length`，`show_count`  
**场景**：评论、描述、消息编辑。

### 3. Select
下拉选择框，支持单选、多选、搜索过滤、分组、自定义选项渲染。  
**主要 Props**：`options`，`value`，`on_change`，`multiple`，`searchable`，`placeholder`  
**场景**：选项枚举、国家选择、标签选取。

### 4. Checkbox
复选框，单独使用或组合成组。支持中间状态（全选）。  
**主要 Props**：`checked`，`on_change`，`indeterminate`，`label`  
**场景**：同意协议、多选列表项。

### 5. Radio
单选框，通常用 `Radio.Group` 包裹以管理互斥值。  
**主要 Props**：`value`，`checked`，`on_change`，`label`  
**场景**：性别选择、支付方式切换。

### 6. Switch
开关切换组件，视觉直观。支持加载状态和禁用。  
**主要 Props**：`checked`，`on_change`，`loading`，`disabled`  
**场景**：启用功能、夜间模式切换。

### 7. Slider
滑动输入条，可设置范围、步长、双滑块（范围选择）。支持标记和刻度。  
**主要 Props**：`min`，`max`，`step`，`value`，`on_change`，`range`，`marks`  
**场景**：音量调节、价格筛选、亮度控制。

### 8. DatePicker
日期选择器，支持年月日面板、快捷选项、日期范围、禁用日期。  
**主要 Props**：`value`，`on_change`，`format`，`disabled_dates`，`range`  
**场景**：生日、订单日期、日程安排。

### 9. TimePicker
时间选择器，可独立或与 DatePicker 配合使用。支持 12/24 小时制、步长设定。  
**主要 Props**：`value`，`on_change`，`format`，`hour_step`，`minute_step`  
**场景**：闹钟、会议时间。

### 10. FileUpload
文件上传组件，支持拖拽、点击上传、预览列表、限制类型和大小。  
**主要 Props**：`accept`，`multiple`，`max_size`，`on_upload`，`list_type`  
**场景**：图片上传、文档提交。

### 11. Autocomplete
自动补全输入框，根据输入实时展示建议列表。支持异步数据、键盘导航。  
**主要 Props**：`value`，`on_change`，`suggestions`，`on_search`，`render_option`  
**场景**：搜索框、标签输入。

### 12. Combobox
组合框，结合了输入和下拉选择，允许自由输入或从选项中选择。  
**主要 Props**：`options`，`value`，`on_change`，`allow_custom`，`filter`  
**场景**：地址选择、可创建新标签。

### 13. OTPInput
一次性验证码输入，每个字符独立格子，自动焦点跳转。  
**主要 Props**：`length`，`value`，`on_complete`，`mask`  
**场景**：短信验证码、双因素认证。

### 14. ColorPicker
颜色选择器，提供色板、滑块、输入框。支持透明度、预设色。  
**主要 Props**：`value`，`on_change`，`presets`，`format`  
**场景**：主题定制、设计工具。

### 15. Rating
星级评分，可显示半星、自定义图标、只读模式。  
**主要 Props**：`value`，`on_change`，`count`，`allow_half`，`readonly`  
**场景**：商品评价、满意度调研。

### 16. Transfer
穿梭框，左右列表移动数据项，常用于权限分配。支持搜索、拖拽排序。  
**主要 Props**：`source_data`，`target_data`，`on_change`，`titles`，`render_item`  
**场景**：角色授权、多选迁移。

---

## 三、数据展示（16 个）

### 1. Table
功能完整的表格，支持排序、筛选、分页、固定列、行选择、可展开行。采用虚拟化处理大数据量。  
**主要 Props**：`columns`，`data`，`pagination`，`on_sort`，`on_filter`，`selected_rows`  
**场景**：数据报表、用户列表、订单管理。

### 2. VirtualList
只渲染可见区域的列表，支持动态高度和不固定行数。百万级数据无压力。  
**主要 Props**：`data`，`item_height`，`overscan`，`render_item`  
**场景**：聊天消息、日志流、超长选择列表。

### 3. List
通用列表，提供基本结构（头部、底部、项分隔）。可嵌套任意内容。  
**主要 Props**：`data_source`，`render_item`，`divider`，`header`，`footer`  
**场景**：联系人、设置菜单。

### 4. Card
卡片容器，提供标题、封面、操作区等插槽。支持阴影、边框样式。  
**主要 Props**：`title`，`cover`，`actions`，`hoverable`，`bordered`  
**场景**：产品卡片、文章摘要。

### 5. Badge
徽标，用于显示数量或状态点。可附着于图标或文字。  
**主要 Props**：`count`，`dot`，`color`，`overflow_count`，`children`  
**场景**：未读消息、购物车数量。

### 6. Avatar
头像，支持图片、文字缩写、图标。可设置尺寸、形状（圆/方）。  
**主要 Props**：`src`，`alt`，`size`，`shape`，`fallback`  
**场景**：用户头像、团队展示。

### 7. Tag
标签/芯片，用于标记属性或分类。可关闭、可选、可链接。  
**主要 Props**：`color`，`closable`，`on_close`，`icon`，`children`  
**场景**：文章标签、过滤条件。

### 8. Progress
进度条，展示百分比、步骤进度。支持圆形和线形，动画过渡。  
**主要 Props**：`percent`，`type`（line/circle），`status`，`show_info`  
**场景**：加载进度、任务完成度。

### 9. Skeleton
骨架屏，内容加载时的占位动画。可指定形状和段落行数。  
**主要 Props**：`type`（text/card/avatar），`active`，`rows`  
**场景**：页面初始加载、列表占位。

### 10. InfiniteScroll
无限滚动容器，触底自动加载更多数据。内置加载中/到底提示。  
**主要 Props**：`on_load_more`，`has_more`，`loader`，`threshold`  
**场景**：社交动态、无限商品列表。

### 11. Timeline
时间轴，垂直展示事件流。支持左右交替、自定义节点图标和颜色。  
**主要 Props**：`items`（时间、标题、描述），`mode`，`pending`  
**场景**：订单物流、版本更新记录。

### 12. Tree
树形控件，展示层级数据。支持展开折叠、选中、拖拽排序、异步加载。  
**主要 Props**：`data`，`default_expanded_keys`，`on_select`，`load_data`  
**场景**：组织架构、目录树。

### 13. Statistic
统计数值展示，可包含标题、前后缀、趋势箭头。动画数字滚动。  
**主要 Props**：`title`，`value`，`precision`，`prefix`，`suffix`，`trend`  
**场景**：仪表盘 KPIs、数据面板。

### 14. DescriptionList
描述列表，用于键值对展示。支持栅格列数配置。  
**主要 Props**：`items`（标签、值），`column`，`layout`（水平/垂直）  
**场景**：详情页属性、用户信息。

### 15. Carousel
走马灯/轮播图，自动播放或手动切换内容。支持淡入、滑动效果。  
**主要 Props**：`autoplay`，`interval`，`effect`，`children`  
**场景**：广告横幅、产品图集。

### 16. Empty
空状态组件，包含插图、描述和操作按钮。  
**主要 Props**：`description`，`image`，`action`  
**场景**：无数据列表、搜索无结果。

---

## 四、反馈（11 个）

### 1. Dialog
对话框，模态或非模态，用于确认、表单、信息展示。支持拖拽、全屏。  
**主要 Props**：`open`，`on_close`，`title`，`footer`，`width`  
**场景**：删除确认、编辑表单。

### 2. Drawer
抽屉面板，从屏幕边缘滑出。支持多层嵌套。  
**主要 Props**：`open`，`placement`，`width`，`on_close`，`children`  
**场景**：详情侧边栏、移动端菜单。

### 3. Popover
气泡弹出框，通常用于点击触发。可包含标题、内容、操作。  
**主要 Props**：`trigger`，`content`，`placement`，`visible`  
**场景**：帮助提示、快捷操作。

### 4. Tooltip
文字提示，悬停或聚焦时显示简短说明。支持自定义颜色和方向。  
**主要 Props**：`title`，`placement`，`color`，`children`  
**场景**：图标说明、截断文本补全。

### 5. Toast
全局轻量通知，自动消失。支持成功、错误、信息等变体，可组合多个。  
**主要 Props**：`message`，`duration`，`variant`，`on_close`  
**场景**：操作反馈、系统提示。

### 6. Alert
内联警告横幅，展示重要信息或错误。可关闭，支持标题和图标。  
**主要 Props**：`type`，`message`，`closable`，`banner`（通栏模式）  
**场景**：表单错误、系统通知。

### 7. Modal
模态框基元（偏底层），提供遮罩、焦点锁定和可访问性支持。Dialog/Drawer 基于此构建。  
**主要 Props**：`open`，`on_close`，`mask_closable`，`children`  
**场景**：需模态交互的任何场景。

### 8. ContextMenu
右键菜单，提供操作列表。支持图标、分割线、子菜单。  
**主要 Props**：`items`，`on_click`，`trigger`（右键/长按）  
**场景**：数据表格行操作、文件管理。

### 9. CommandPalette
命令面板，类似 Spotlight，支持模糊搜索、键盘导航、异步加载命令。  
**主要 Props**：`commands`，`on_select`，`placeholder`，`hotkey`  
**场景**：全局搜索、快速导航。

### 10. Notification
通知中心，聚合多条通知，支持已读标记、操作按钮、展开详情。  
**主要 Props**：`notifications`，`on_mark_read`，`max_count`  
**场景**：系统消息、工作流提醒。

### 11. Result
结果页，用于反馈操作结束状态（成功、失败、等待），包含图标、标题、操作指引。  
**主要 Props**：`status`，`title`，`sub_title`，`extra`  
**场景**：支付结果、提交完成。

---

## 五、导航（11 个）

### 1. Breadcrumb
面包屑导航，显示当前页面路径，支持点击跳转、分隔符自定义。  
**主要 Props**：`items`，`separator`，`on_click`  
**场景**：深层级页面导航。

### 2. Menu
垂直/水平菜单，支持内联子菜单、选中高亮、禁用项。  
**主要 Props**：`items`，`mode`，`selected_keys`，`on_select`，`collapsible`  
**场景**：后台侧边栏、顶部导航。

### 3. Tabs
标签页切换，支持多种样式（线型、卡片型），可关闭、新增、拖拽排序。  
**主要 Props**：`active_key`，`on_change`，`items`，`type`  
**场景**：多视图切换、设置分组。

### 4. Pagination
分页器，控制大量数据的分页浏览。支持简洁/完整模式、页码跳转、每页条数选择。  
**主要 Props**：`current`，`total`，`page_size`，`on_change`  
**场景**：表格分页、搜索结果。

### 5. Stepper
步骤条，引导用户完成多步流程。支持水平和垂直布局，状态图标自定义。  
**主要 Props**：`current`，`steps`，`direction`，`on_step_click`  
**场景**：注册向导、订单流程。

### 6. Navbar
响应式导航栏，通常包含 Logo、菜单、操作区。移动端自动折叠为汉堡菜单。  
**主要 Props**：`logo`，`items`，`actions`，`mobile_breakpoint`  
**场景**：网站顶部、应用标题栏。

### 7. Sidebar
可折叠的侧边导航，支持嵌套菜单、展开/收起动画、迷你模式。  
**主要 Props**：`collapsed`，`on_collapse`，`width`，`items`  
**场景**：后台管理系统主布局。

### 8. Anchor
锚点，监听页面滚动，高亮当前段落对应的链接。  
**主要 Props**：`items`（id、标题），`offset`，`on_click`  
**场景**：长文档目录、FAQ 快速跳转。

### 9. BackTop
返回顶部按钮，页面滚动一定距离后出现，平滑滚动。  
**主要 Props**：`visibility_height`，`target`，`duration`  
**场景**：长列表、长文章。

### 10. Dropdown
下拉菜单，点击触发菜单弹出，可嵌套更多链接或操作。  
**主要 Props**：`trigger`，`items`，`placement`，`on_click`  
**场景**：用户菜单、更多操作。

### 11. Affix
固钉，使元素在滚动到指定位置时固定，离开范围时恢复。  
**主要 Props**：`offset_top`，`target`，`on_change`  
**场景**：固顶搜索栏、侧边广告。

---

## 六、通用（13 个）

### 1. Button
按钮，支持多种变体（填充、描边、文字、图标），内置加载状态。  
**主要 Props**：`variant`，`loading`，`disabled`，`on_click`，`children`  
**场景**：所有操作触发。

### 2. IconButton
图标按钮，只显示图标，适合工具栏或紧凑区域。  
**主要 Props**：`icon`，`variant`，`size`，`on_click`  
**场景**：工具栏、操作列。

### 3. Link
文本链接，可设置跳转、颜色、下划线。支持外部/路由链接。  
**主要 Props**：`to`，`color`，`underline`，`on_click`  
**场景**：导航文字、查看更多。

### 4. Collapse
折叠面板，展开/收起内容区域。支持手风琴模式和自定义图标。  
**主要 Props**：`items`（标题、内容），`accordion`，`default_active_keys`  
**场景**：FAQ、高级设置。

### 5. Divider
分割线，可带文字、调整方向、虚线。  
**主要 Props**：`orientation`，`text`，`dashed`  
**场景**：内容分隔、操作分组。

### 6. ScrollArea
自定义滚动区域，可设置滚动条样式，支持自动隐藏、横向滚动。  
**主要 Props**：`height`，`scrollbar_visible`，`on_scroll`  
**场景**：固定高度列表、面板内容。

### 7. SignaturePad
手写签名板，基于 Canvas/Touch，支持清除、笔触颜色调整、导出图片。  
**主要 Props**：`pen_color`，`on_save`，`width`，`height`  
**场景**：电子签名、批注。

### 8. Chip
紧凑型标签，可包含图标、头像，支持删除。  
**主要 Props**：`label`，`icon`，`closable`，`on_close`  
**场景**：输入提示、选中过滤器。

### 9. Code
代码块，支持语法高亮（通过特性标记可选）、行号、复制按钮。  
**主要 Props**：`code`，`language`，`show_line_numbers`，`copyable`  
**场景**：文档、技术博客。

### 10. KeyboardKey
键盘按键样式，用于指示快捷键。  
**主要 Props**：`keys`（如 "Ctrl + C"），`size`  
**场景**：快捷键说明、游戏操作提示。

### 11. Spoiler
剧透/隐藏内容块，点击后显示。  
**主要 Props**：`title`，`hidden_content`，`blur`  
**场景**：敏感信息、答案隐藏。

### 12. Watermark
水印组件，在内容区域平铺文字或图片水印。  
**主要 Props**：`text`，`image_url`，`rotate`，`opacity`  
**场景**：机密文档、版权保护。

### 13. CopyToClipboard
一键复制组件，包裹子元素并监听复制事件。复制后提供反馈。  
**主要 Props**：`text`，`on_copy`，`tooltip`  
**场景**：代码片段、分享链接。

---

## 七、拖拽（6 个）

### 1. DragDrop
拖拽上下文提供者，定义可拖拽区域和放置目标。通常是其他拖拽组件的基础。  
**主要 Props**：`on_drag_end`，`drag_handle`  
**场景**：排序、文件拖放。

### 2. SortableList
可排序列表，基于 DragDrop，项之间可拖拽重排，带有动画。  
**主要 Props**：`items`，`on_reorder`，`render_item`，`axis`  
**场景**：任务列表排序、图片排序。

### 3. ResizeHandle
可拖拽调整尺寸的把手，常用于与 Splitter 或自定义面板配合。  
**主要 Props**：`direction`，`on_resize`，`min_size`  
**场景**：自定义面板调整。

### 4. FileDropZone
文件拖放区域，检测拖入文件并触发上传或处理。视觉反馈高亮。  
**主要 Props**：`on_drop`，`accept`，`multiple`，`children`  
**场景**：文件上传、资源导入。

### 5. DragHandle
拖拽把手，单独使用时可赋予任何元素可拖拽移动能力（例如悬浮窗）。  
**主要 Props**：`axis`，`on_drag`  
**场景**：可移动对话框、自定义工具栏。

### 6. TransferList
穿梭框的列表部分，内部集成拖拽、多选、搜索。通常与 Transfer 复合组件搭配。  
**主要 Props**：`data`，`selected_keys`，`on_change`，`render_item`  
**场景**：权限分配列表。

---

## 八、图表（8 个）

所有图表组件遵循 Headless（数据处理）+ Styled（Canvas/SVG 渲染）模式，数据通过信号传入，支持响应式更新和主题适配。

### 1. LineChart
折线图，展示趋势变化。支持多条折线、区域填充、标记点、平滑曲线。  
**主要 Props**：`data`，`x_field`，`y_fields`，`smooth`，`area`  
**场景**：股价走势、流量监控。

### 2. BarChart
柱状图，比较分类数据。支持垂直/水平、堆叠、分组、柱形圆角。  
**主要 Props**：`data`，`x_field`，`y_fields`，`stacked`，`horizontal`  
**场景**：销售额对比、投票结果。

### 3. PieChart
饼图，展示占比。支持环形图、玫瑰图、标签引导线。  
**主要 Props**：`data`，`name_field`，`value_field`，`inner_radius`  
**场景**：市场份额、磁盘用量。

### 4. AreaChart
面积图，类似折线图但下方填充颜色，强调数量变化幅度。  
**主要 Props**：`data`，`x_field`，`y_fields`，`stacked`  
**场景**：累积数据、区域占比。

### 5. ScatterChart
散点图，揭示两个变量关系。支持气泡大小、颜色映射。  
**主要 Props**：`data`，`x_field`，`y_field`，`size_field`，`color_field`  
**场景**：用户行为分析、相关性图。

### 6. Heatmap
热力图，用颜色表示矩阵数据密度。支持日历模式、颜色梯度。  
**主要 Props**：`data`（二维数组），`x_labels`，`y_labels`，`color_range`  
**场景**：活动日志、性能矩阵。

### 7. Gauge
仪表盘，显示单个指标值在范围中的位置。支持扇形、圆环样式，阈值颜色分区。  
**主要 Props**：`value`，`min`，`max`，`thresholds`，`label`  
**场景**：CPU 使用率、完成度。

### 8. Sparkline
微型内联图表，无坐标轴，适合嵌入表格或文本中显示趋势。  
**主要 Props**：`data`（数值数组），`type`（line/bar），`width`  
**场景**：数据表格内趋势、仪表盘摘要。

---

## 九、虚拟化（4 个）

### 1. VirtualList
虚拟滚动列表，仅渲染视口内 + 缓冲区项目。支持动态高度（需提供高度测量回调）。  
**主要 Props**：`data`，`item_height`，`overscan`，`render_item`  
**场景**：超长聊天记录、无限日志。

### 2. VirtualGrid
虚拟网格，适用于固定大小的卡片网格布局，支持横向和纵向滚动。  
**主要 Props**：`data`，`column_count`，`row_height`，`render_item`  
**场景**：图片画廊、产品网格。

### 3. VirtualTable
虚拟化表格，在 Table 基础上只渲染可见行和列，支持固定列和表头。  
**主要 Props**：`columns`，`data`，`row_height`，`visible_rows`  
**场景**：百万行数据表格。

### 4. VirtualTree
虚拟化树，平铺树形节点并按需渲染展开的可见节点。  
**主要 Props**：`tree_data`，`item_height`，`render_node`，`default_expanded`  
**场景**：大型文件目录、组织架构。

---

## 十、媒体（4 个）

### 1. Image
增强图片组件，支持懒加载、占位图、加载失败回退、预览放大。  
**主要 Props**：`src`，`alt`，`lazy`，`fallback`，`preview`  
**场景**：内容配图、头像。

### 2. Video
视频播放器，封装播放/暂停、音量、进度条、全屏控制。  
**主要 Props**：`src`，`poster`，`autoplay`，`controls`，`on_play`  
**场景**：视频课程、媒体展示。

### 3. Audio
音频播放组件，简洁的播放条，支持时间显示。  
**主要 Props**：`src`，`autoplay`，`loop`，`on_play`  
**场景**：语音消息、背景音乐控制。

### 4. Icon
统一图标组件，可通过名称或直接传入 SVG 数据渲染。支持旋转、动画。  
**主要 Props**：`name`，`size`，`color`，`spin`  
**场景**：所有图标需求。

---

## 十一、覆盖层与工具（8 个）

### 1. Popconfirm
气泡确认框，点击元素后弹出确认消息，常用于危险操作。  
**主要 Props**：`title`，`on_confirm`，`on_cancel`，`placement`，`children`  
**场景**：删除按钮确认。

### 2. Tour
分布引导，高亮页面元素并解释，支持步骤控制、跳过、完成回调。  
**主要 Props**：`steps`（目标元素、内容），`open`，`on_finish`  
**场景**：新用户引导、功能介绍。

### 3. Spotlight
聚焦高亮，凸显某个元素并遮罩其余部分，常用于演示或强化焦点。  
**主要 Props**：`target`，`content`，`on_close`  
**场景**：教程步骤、模态提示。

### 4. FocusTrap
焦点陷阱，确保焦点在指定区域内循环，常用于模态框内。  
**主要 Props**：`active`，`children`  
**场景**：自定义对话框的无障碍焦点管理。

### 5. Portal
传送门，将子元素渲染到 DOM 树中的指定容器（如 body 末尾），避免层级裁剪。  
**主要 Props**：`container`（目标元素引用），`children`  
**场景**：模态框、全局通知容器。

### 6. VisuallyHidden
视觉上隐藏内容但保留给屏幕阅读器，用于辅助文本。  
**主要 Props**：`children`  
**场景**：仅可访问的标签、描述。

### 7. KeyboardShortcut
全局键盘快捷键监听，触发回调。支持修饰键、范围限定。  
**主要 Props**：`keys`，`on_trigger`，`scope`（组件内/全局）  
**场景**：Ctrl+S 保存、全局搜索唤出。

### 8. Ripple
波纹效果基元，包裹元素后点击产生波纹动画。可按需引入。  
**主要 Props**：`color`，`duration`，`center`  
**场景**：Material 风格按钮点击效果。

---

## 十二、页面模板与结构（8 个）

这些预组合的结构帮助用户快速搭建应用骨架，内部由 Ctrl 布局组件构建。

### 1. PageLayout
基础页面结构：头部、内容、页脚。支持固定头部和侧边栏。  
**主要 Props**：`header`，`content`，`footer`，`sidebar`  
**场景**：标准网站页面。

### 2. DashboardLayout
仪表盘布局：侧边栏 + 顶部导航 + 多卡片内容区。  
**主要 Props**：`sidebar`，`header`，`children`  
**场景**：后台管理面板。

### 3. AuthLayout
认证页面布局：居中卡片，背景装饰。  
**主要 Props**：`children`，`background_image`  
**场景**：登录、注册页。

### 4. LandingPage
落地页模板，提供英雄区、特性、CTA 等分段插槽。  
**主要 Props**：`hero`，`features`，`cta`，`footer`  
**场景**：产品主页、营销页。

### 5. SettingsLayout
设置页面布局：左侧导航分类，右侧内容区域。  
**主要 Props**：`menu_items`，`content`  
**场景**：用户设置、系统配置。

### 6. Wizard
向导布局，结合 Stepper 和内容切换，提供上一步/下一步操作。  
**主要 Props**：`steps`，`on_finish`，`children`（步骤渲染函数）  
**场景**：注册流程、安装向导。

### 7. Shell
应用 Shell 结构：包含全局导航栏、侧边栏、主要内容区和可选页脚。  
**主要 Props**：`navbar`，`sidebar`，`children`  
**场景**：通用应用外壳。

### 8. Blank
空白布局，仅提供最小容器和全局主题注入，给予最大自由度。  
**主要 Props**：`children`  
**场景**：完全自定义页面。

---

## 十三、动画与过渡（5 个）

### 1. Motion
单个元素的进出场动画或属性动画。通过声明式属性控制。  
**主要 Props**：`animation`（FadeIn, SlideUp 等），`duration`，`delay`，`repeat`  
**场景**：列表项进场、对话框淡入。

### 2. Transition
包裹元素，当 `in` 属性变化时自动执行进入/离开动画，保留移除动画。  
**主要 Props**：`in`，`enter`，`exit`，`duration`  
**场景**：条件渲染的元素动画。

### 3. AnimatePresence
当子元素被移除时，先执行动画再移除。需配合 `Transition` 或 `Motion`。  
**主要 Props**：`children`，`on_exit_complete`  
**场景**：路由切换、通知移除。

### 4. Stagger
交错动画容器，使子元素以延迟间隔依次播放动画。  
**主要 Props**：`stagger_delay`，`children`，`animation`  
**场景**：列表项按序飞入、网格加载。

### 5. LazyMotion
按需加载动画特征，减小初始包体积。包裹需要动画的子组件，动态注入动画配置。  
**主要 Props**：`features`（需加载的动画模块），`children`  
**场景**：优化加载性能，仍然保留动画能力。

---

以上共计 **120 个组件**，覆盖布局、表单、数据展示、反馈、导航、通用、拖拽、图表、虚拟化、媒体、覆盖层与工具、页面模板、动画等全部领域。每个组件均提供 **Headless 行为基元** 与 **Styled 预设变体**，配合全局主题和平台适配器，让开发者能够以“搭积木”的方式极速构建美观、可访问、跨平台的 Rust 应用。













## ==工具函数API设计==

除了丰富的展示型组件，Ctrl 同样提供一套**功能强大的非展示型 API 工具函数**。它们深度集成 Dioxus 的响应式信号系统，充分利用 Rust 的类型安全、异步并发和宏能力，旨在消除样板代码，提升开发体验，并保持与 Ctrl 组件一致的“零心智负担”设计哲学。

以下是分类设计的工具函数集：

---

## 一、状态管理增强（Signals & State Hooks）

### 1. `use_signal_sync`
**用途**：创建同步信号，确保 `set` 调用后的后续代码能立即读取到最新值（基于 Dioxus 的 `use_signal` 封装，提供同步刷新选项）。  
**签名**：`fn use_signal_sync<T>(init: impl FnOnce() -> T) -> Signal<T>`  
**场景**：需要立即同步读取更新值的场景，如表单校验后立即读取。

### 2. `use_toggle`
**用途**：布尔值切换钩子，返回 `(Signal<bool>, impl Fn() -> bool)`，后者可直接作为 `on_click` 回调。  
**签名**：`fn use_toggle(init: bool) -> (Signal<bool>, impl Fn() -> bool)`  
**场景**：对话框开关、菜单显示隐藏。

### 3. `use_previous`
**用途**：跟踪一个信号的“上一次渲染时的值”。返回只读信号。  
**签名**：`fn use_previous<T: PartialEq + Clone>(value: Signal<T>) -> ReadOnlySignal<Option<T>>`  
**场景**：比较新旧值差异，触发动画或副作用。

### 4. `use_reducer`
**用途**：类似 React 的 `useReducer`，通过派发 Action 更新复杂状态。基于 `use_signal` 构建。  
**签名**：`fn use_reducer<S, A>(reducer: fn(S, A) -> S, init: S) -> (Signal<S>, impl Fn(A))`  
**场景**：组件内部状态逻辑复杂、存在多种操作的状态机。

### 5. `use_controlled`
**用途**：管理受控/非受控组件状态：如果提供了外部信号则直接使用，否则创建内部状态。  
**签名**：`fn use_controlled<T>(external: Option<Signal<T>>, default: T) -> Signal<T>`  
**场景**：开发可复用表单控件，同时支持受控和非受控用法。

### 6. `use_undomanager`
**用途**：在信号上提供撤销/重做栈，操作记录自动保存。  
**签名**：`fn use_undomanager<T: Clone + PartialEq>(signal: Signal<T>) -> UndoManager<T>`  
**场景**：文本编辑器、画图工具等需撤销操作。

---

## 二、副作用与异步（Effect & Async Hooks）

### 7. `use_effect_with`
**用途**：依赖追踪副作用，仅在指定的依赖信号变化时执行，自动清理上一个副作用。  
**签名**：`fn use_effect_with(deps: impl Deps, effect: impl FnOnce() -> Option<Cleanup>)`  
**场景**：订阅外部事件、设置定时器等需要清理的场景。

### 8. `use_resource`
Ctrl 增强了 Dioxus 原生 `use_resource`，提供更多选项：
**签名**：`fn use_resource<F, T>(fetcher: impl Fn() -> F, opts: ResourceOptions) -> Resource<T>`  
**扩展功能**：
- `stale_while_revalidate`：SWR 缓存策略。
- `retry`：失败重试次数与间隔。
- `on_error` / `on_success` 回调。
**场景**：数据获取，如 API 请求、数据库读取。

### 9. `use_mutation`
**用途**：执行副作用操作（增删改），返回 `execute` 函数和状态（`idle | loading | success | error`）。  
**签名**：`fn use_mutation<F, I, O>(mutator: F) -> Mutation<O>`  
**场景**：表单提交、删除数据等写操作。

### 10. `use_debounce`
**用途**：对信号或回调进行防抖，返回防抖后的信号或稳定值。  
**签名**：`fn use_debounce<T: Clone>(source: Signal<T>, delay: Duration) -> ReadOnlySignal<T>`  
**场景**：搜索输入框实时搜索。

### 11. `use_throttle`
**用途**：节流处理，限制函数或信号更新频率。  
**签名**：`fn use_throttle<T: Clone>(source: Signal<T>, limit: Duration) -> ReadOnlySignal<T>`  
**场景**：滚动事件监听、窗口大小变化。

### 12. `use_interval` / `use_timeout`
**用途**：声明式定时器，组件卸载时自动清除。  
**签名**：`fn use_interval(callback: impl FnMut(), interval: Duration) -> IntervalHandle`  
**场景**：轮询数据、倒计时、动画帧。

---

## 三、上下文与注入（Context & Injection）

### 13. `provide_context_with`
**用途**：在渲染时动态提供上下文，并基于现有上下文计算新值。  
**签名**：`fn provide_context_with<T: Clone + 'static>(builder: impl FnOnce() -> T, children: Element) -> Element`  
**场景**：主题覆盖、局部配置注入。

### 14. `use_or_provide`
**用途**：尝试获取上下文，如果不存在则创建并提供。常用于可选全局服务（如通知中心）。  
**签名**：`fn use_or_provide<T: Clone + Default + 'static>() -> Signal<T>`  
**场景**：`use_toast` 的实现基础，按需初始化全局组件。

---

## 四、平台抽象工具（Platform Utilities）

### 15. `use_platform`
**用途**：获取当前平台适配器引用，访问平台特定能力（如 DOM 元素、窗口尺寸、系统主题）。  
**签名**：`fn use_platform() -> Platform`  
**场景**：需要直接操作平台 API（如读取剪贴板、获取电池状态）的自定义逻辑。

### 16. `use_media_query`
**用途**：监听 CSS 媒体查询变化，返回布尔信号。  
**签名**：`fn use_media_query(query: &str) -> Signal<bool>`  
**场景**：响应式布局，根据屏幕宽度切换组件变体。

### 17. `use_breakpoint`
**用途**：基于内置断点（xs, sm, md, lg, xl）返回当前激活断点的信号。  
**签名**：`fn use_breakpoint() -> Signal<Breakpoint>`  
**场景**：与 `use_media_query` 类似，但提供更语义化的断点枚举。

### 18. `use_container_query`
**用途**：监听自身容器尺寸变化，返回宽度/高度信号。基于 ResizeObserver。  
**签名**：`fn use_container_query() -> ContainerSize`  
**场景**：组件根据自身宽度自适应（如按钮文字隐藏为图标）。

### 19. `use_color_scheme`
**用途**：获取系统颜色模式（亮色/暗色），返回 `Signal<ColorScheme>`，可跟随系统或手动切换。  
**场景**：全局主题切换，自动适配系统。

### 20. `use_clipboard`
**用途**：提供 `copy(text)` 和 `read()` 函数，封装异步剪贴板操作。  
**签名**：`fn use_clipboard() -> Clipboard`  
**场景**：一键复制、粘贴功能。

---

## 五、焦点与键盘（Focus & Keyboard）

### 21. `use_focus`
**用途**：管理元素焦点，返回焦点信号和 `focus()`/`blur()` 方法。  
**签名**：`fn use_focus() -> FocusHandle`  
**场景**：自动聚焦输入框、焦点管理。

### 22. `use_focus_within`
**用途**：监听某个容器内是否包含焦点元素。  
**签名**：`fn use_focus_within(container: ElementId) -> Signal<bool>`  
**场景**：下拉菜单关闭时判断焦点是否离开。

### 23. `use_keyboard`
**用途**：注册键盘事件监听，自动清理，支持组合键过滤。  
**签名**：`fn use_keyboard(keys: &[KeyCombo], handler: impl Fn(KeyboardEvent))`  
**场景**：全局快捷键（如 Ctrl+S）、游戏控制。

### 24. `use_active_element`
**用途**：跟踪当前聚焦的 DOM 元素，返回元素 ID 或 null。  
**场景**：可访问性调试、工具栏状态。

---

## 六、动画与过渡（Animation Utilities）

### 25. `use_spring`
**用途**：创建弹簧物理动画信号，目标值变化时平滑过渡。  
**签名**：`fn use_spring(target: Signal<f64>, config: SpringConfig) -> Signal<f64>`  
**场景**：数值动画（如进度条、拖拽回弹）。

### 26. `use_transition`
**用途**：标记非紧急更新，在后台准备新状态时保持当前 UI 可交互。  
**签名**：`fn use_transition() -> (bool, impl Fn(impl FnOnce()))`  
**场景**：切换标签页时避免加载状态闪屏。

### 27. `use_animation_frame`
**用途**：在每帧动画前执行回调，提供时间戳，组件卸载时停止。  
**签名**：`fn use_animation_frame(callback: impl FnMut(f64))`  
**场景**：自定义粒子效果、Canvas 绘制循环。

---

## 七、持久化与存储（Persistence）

### 28. `use_persisted_signal`
**用途**：创建自动持久化到本地存储的信号，支持 `localStorage`（Web）、文件（桌面）或内存（SSR）。  
**签名**：`fn use_persisted_signal<T: Serialize + DeserializeOwned>(key: &str, default: T) -> Signal<T>`  
**场景**：保存用户偏好、表单草稿。

### 29. `use_storage`
**用途**：通用键值存储钩子，提供 `get`/`set`/`remove` 函数，封装存储后端。  
**签名**：`fn use_storage() -> StorageAdapter`  
**场景**：临时缓存、令牌存储。

### 30. `use_session`
**用途**：会话级别存储（页面刷新后仍存在，关闭标签页后清除）。  
**签名**：`fn use_session<T: Serialize + DeserializeOwned>(key: &str, default: T) -> Signal<T>`  
**场景**：向导步骤信息、搜索过滤条件。

---

## 八、DOM 与元素操作（DOM Helpers）

### 31. `use_element_ref`
**用途**：获取元素的引用，用于直接操作 DOM（仅在 Web/Desktop 可用）。  
**签名**：`fn use_element_ref() -> NodeRef`  
**场景**：集成第三方库、测量尺寸。

### 32. `use_resize_observer`
**用途**：监听元素尺寸变化，返回宽高信号。  
**签名**：`fn use_resize_observer(ref: NodeRef) -> ReadOnlySignal<Size>`  
**场景**：图表自适应、自定义滚动条。

### 33. `use_intersection_observer`
**用途**：监听元素可见性，返回 `is_intersecting` 信号。  
**签名**：`fn use_intersection_observer(ref: NodeRef, options: IntersectionOptions) -> Signal<bool>`  
**场景**：懒加载图片、无限滚动触发器。

### 34. `use_mutation_observer`
**用途**：监听子元素变化（如属性、子节点）。  
**签名**：`fn use_mutation_observer(ref: NodeRef, callback: impl Fn(MutationRecord))`  
**场景**：自定义富文本编辑器监听。

---

## 九、表单与验证（Form Utilities）

### 35. `use_form`
**用途**：创建表单状态管理，提供 `values`、`errors`、`touched` 信号，以及 `handle_submit`。  
**签名**：`fn use_form<F: FormSchema>(schema: F) -> FormInstance<F>`  
**场景**：复杂表单验证和提交。

### 36. `use_field`
**用途**：为单个表单字段提供状态和验证逻辑，自动连接到父 `Form` 上下文。  
**签名**：`fn use_field<F, K: FieldKey>(form: FormInstance<F>, key: K) -> FieldController`  
**场景**：封装自定义输入组件，保持表单一致性。

### 37. `use_form_validator`
**用途**：注册校验器函数，依赖其他字段值进行联动校验。  
**签名**：`fn use_form_validator<F>(form: FormInstance<F>, validator: impl Fn(&F) -> Result<(), ValidationError>)`  
**场景**：确认密码、日期范围校验。

---

## 十、路由与导航（Routing Utilities）

### 38. `use_router`
**用途**：获取当前路由信息和导航方法，与 `dioxus-router` 深度集成。  
**签名**：`fn use_router() -> RouterContext`  
**场景**：编程式导航、获取当前路径参数。

### 39. `use_search_params`
**用途**：读取和设置 URL 查询参数，返回信号。  
**签名**：`fn use_search_params() -> SearchParams`  
**场景**：搜索过滤、分页参数同步。

### 40. `use_breadcrumbs`
**用途**：自动根据当前路由生成面包屑数据，可定制映射。  
**签名**：`fn use_breadcrumbs(mapping: BreadcrumbMap) -> Signal<Vec<BreadcrumbItem>>`  
**场景**：与 `Breadcrumb` 组件配合，自动生成面包屑导航。

---

## 十一、国际化（i18n Utilities）

### 41. `use_locale`
**用途**：获取当前语言环境信号和切换语言的方法。  
**签名**：`fn use_locale() -> LocaleContext`  
**场景**：语言切换器、日期格式化。

### 42. `use_translation`
**用途**：翻译函数钩子，返回 `t(key, params)` 函数，响应式切换语言。  
**签名**：`fn use_translation() -> impl Fn(&str) -> String`  
**场景**：业务组件内文本翻译。

### 43. `use_format_date` / `use_format_number`
**用途**：基于当前语言环境格式化日期和数字。  
**签名**：`fn use_format_date() -> impl Fn(DateTime) -> String`  
**场景**：数据显示格式化，自动适配不同地区。

---

## 十二、无障碍增强（Accessibility Utilities）

### 44. `use_announce`
**用途**：发送一条消息给屏幕阅读器（ARIA live region）。  
**签名**：`fn use_announce() -> impl Fn(&str, AnnounceMode)`  
**场景**：动态内容变化通知（如“数据加载完成”）。

### 45. `use_focus_visible`
**用途**：判断当前焦点是否为键盘导航触发（`:focus-visible` 逻辑），返回信号。  
**场景**：仅在键盘导航时显示焦点环。

### 46. `use_id`
**用途**：生成唯一、稳定的 ID，用于关联 label 和表单元素。  
**签名**：`fn use_id() -> String`  
**场景**：表单控件可访问性必需的 `for`/`id` 绑定。

---

## 十三、工具宏（Utility Macros）

### 47. `classnames!` 宏
**用途**：动态拼接 CSS 类名，条件表达式简洁。  
**签名**：`classnames!("btn", is_active => "btn-active", color_class)`  
**场景**：任何需要组合多个类名的位置。

### 48. `style!` 宏
**用途**：类型安全的内联样式生成，支持主题令牌插入和响应式样式。  
**签名**：`style!(padding: 8px, background: token("surface"), if dark => color: white)`  
**场景**：快速编写内联样式，并利用编译时检查。

### 49. `on_event!` 宏
**用途**：简化事件处理闭包编写，自动提取需要的数据。  
**签名**：`on_event!(click => |e| { ... })`  
**场景**：减少样板闭包，提高可读性。

### 50. `slot!` 宏
**用途**：在组件内部定义命名插槽，让父组件填充内容。  
**场景**：开发复合组件时定义 Header、Footer 等。

---

## 十四、调试与开发工具（DevTools Utilities）

### 51. `use_why_did_you_update`
**用途**：开发模式下追踪组件重渲染原因，比较前后 props 差异并打印。  
**签名**：`fn use_why_did_you_update(props: &Props, component_name: &str)`  
**场景**：性能优化调试。

### 52. `use_lifecycle_log`
**用途**：记录组件挂载、更新、卸载的生命周期事件（仅 debug 构建）。  
**场景**：追踪组件行为。

### 53. `CtrlPerf::start_trace` / `stop_trace`
**用途**：程序化控制性能面板记录，用于定位特定操作瓶颈。

---

## 设计总结

Ctrl 的非展示型工具函数库与组件库紧密配合，提供完整的应用开发基础。它们共享同样的设计原则：
- **类型安全**：所有输入输出强类型，宏在编译期校验。
- **信号原生**：一切状态和副作用通过 `Signal` 传递，无缝结合 Dioxus 的更新机制。
- **跨平台**：通过 `Platform` trait 隔离 Web/Desktop/SSR 差异，工具函数在后台自动适配。
- **渐进式**：函数之间可独立使用，也可组合构建更复杂的抽象（如 `use_form` 内用 `use_persisted_signal` 实现自动保存）。
- **零心智负担**：命名一致，自动清理，自带文档，符合 Rust 习惯。

这套工具集覆盖了真实应用开发中 90% 的非展示需求，开发者只需关注业务逻辑，其余交给 Ctrl。























## ==组件库的目录结构设计==



好的，以下是 **Ctrl 组件库的模块化目录结构设计**。这套结构严格遵循“核心抽象 → 无样式行为 → 预设样式 → 复合组件”的分层思想，并且高度支持按需引入、独立测试和社区扩展。

---

## 设计原则

- **清晰分层**：目录结构直接反映架构图（Core → Hooks → Primitives → Styled → Components → Templates）。
- **高内聚、低耦合**：每一个组件、每一个工具函数都有自己独立的文件，便于阅读、维护和贡献。
- **Feature Flag 驱动**：通过 Cargo features 实现按需编译，用户仅为一个按钮引入整个图表库。
- **宏独立 crate**：过程宏（`#[ctrl_props]` 等）放在单独的 proc-macro crate 中，符合 Rust 生态惯例。
- **命名空间友好**：通过 `prelude` 提供最常用导入，同时保留完整路径给高级用户。

---

## 项目根目录结构

```
ctrl-workspace/
├── Cargo.toml                # workspace 根配置
├── README.md
├── book/                     # 文档与交互式示例源码
├── examples/                 # 示例应用
├── ctrl/                     # 主 UI 库 crate
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── core/
│       ├── hooks/
│       ├── primitives/
│       ├── styled/
│       ├── components/
│       ├── animation/
│       ├── theme/
│       ├── platform/
│       ├── i18n/
│       ├── utils/
│       └── prelude.rs
├── ctrl-macros/              # 过程宏 proc-macro crate
│   ├── Cargo.toml
│   └── src/
└── ctrl-icons/               # 可选：图标 crate（生成代码或基于 dioxus-free-icons）
```

---

## 主 crate：`ctrl` 详细目录

```
ctrl/src/
├── lib.rs                    # crate 入口，条件编译模块，重新导出
│
├── core/                     # 核心抽象与全局类型
│   ├── mod.rs
│   ├── platform.rs           # Platform trait 定义
│   ├── types.rs              # Color, Size, Breakpoint, ElementId 等基础类型
│   ├── context.rs            # CtrlProvider 组件，注入 Theme/Locale/Platform
│   ├── state.rs              # 通用交互状态（如 CommonState），供 primitives 复用
│   └── tokens.rs             # DesignTokens 结构体定义
│
├── hooks/                    # 全部 use_* 工具函数
│   ├── mod.rs
│   ├── signal.rs             # use_signal_sync, use_toggle, use_previous, use_reducer, use_controlled, use_undomanager
│   ├── effect.rs             # use_effect_with, use_resource, use_mutation, use_debounce, use_throttle, use_interval, use_timeout
│   ├── context.rs            # provide_context_with, use_or_provide, use_platform, use_theme, use_locale
│   ├── platform.rs           # use_media_query, use_breakpoint, use_container_query, use_color_scheme, use_clipboard
│   ├── focus.rs              # use_focus, use_focus_within, use_keyboard, use_active_element
│   ├── animation.rs          # use_spring, use_transition, use_animation_frame
│   ├── persistence.rs        # use_persisted_signal, use_storage, use_session
│   ├── dom.rs                # use_element_ref, use_resize_observer, use_intersection_observer, use_mutation_observer
│   ├── form.rs               # use_form, use_field, use_form_validator
│   ├── router.rs             # use_router, use_search_params, use_breadcrumbs
│   ├── i18n.rs               # use_translation, use_format_date, use_format_number
│   ├── a11y.rs               # use_announce, use_focus_visible, use_id
│   └── dev.rs                # use_why_did_you_update, use_lifecycle_log
│
├── primitives/               # 无样式行为组件（Headless）
│   ├── mod.rs                # 重新导出所有基元组件
│   ├── layout/
│   │   ├── mod.rs
│   │   ├── flex.rs
│   │   ├── grid.rs
│   │   ├── stack.rs
│   │   ├── container.rs
│   │   ├── splitter.rs
│   │   ├── aspect_ratio.rs
│   │   ├── resizable.rs
│   │   ├── masonry.rs
│   │   ├── wrap.rs
│   │   └── spacer.rs
│   ├── form/
│   │   ├── mod.rs
│   │   ├── input.rs
│   │   ├── textarea.rs
│   │   ├── select.rs
│   │   ├── checkbox.rs
│   │   ├── radio.rs
│   │   ├── switch.rs
│   │   ├── slider.rs
│   │   ├── date_picker.rs
│   │   ├── time_picker.rs
│   │   ├── file_upload.rs
│   │   ├── autocomplete.rs
│   │   ├── combobox.rs
│   │   ├── otp_input.rs
│   │   ├── color_picker.rs
│   │   ├── rating.rs
│   │   └── transfer.rs
│   ├── data_display/
│   │   ├── mod.rs
│   │   ├── table.rs
│   │   ├── virtual_list.rs
│   │   ├── list.rs
│   │   ├── card.rs
│   │   ├── badge.rs
│   │   ├── avatar.rs
│   │   ├── tag.rs
│   │   ├── progress.rs
│   │   ├── skeleton.rs
│   │   ├── infinite_scroll.rs
│   │   ├── timeline.rs
│   │   ├── tree.rs
│   │   ├── statistic.rs
│   │   ├── description_list.rs
│   │   ├── carousel.rs
│   │   └── empty.rs
│   ├── feedback/
│   │   ├── mod.rs
│   │   ├── dialog.rs
│   │   ├── drawer.rs
│   │   ├── popover.rs
│   │   ├── tooltip.rs
│   │   ├── toast.rs
│   │   ├── alert.rs
│   │   ├── modal.rs
│   │   ├── context_menu.rs
│   │   ├── command_palette.rs
│   │   ├── notification.rs
│   │   └── result.rs
│   ├── navigation/
│   │   ├── mod.rs
│   │   ├── breadcrumb.rs
│   │   ├── menu.rs
│   │   ├── tabs.rs
│   │   ├── pagination.rs
│   │   ├── stepper.rs
│   │   ├── navbar.rs
│   │   ├── sidebar.rs
│   │   ├── anchor.rs
│   │   ├── back_top.rs
│   │   ├── dropdown.rs
│   │   └── affix.rs
│   ├── general/
│   │   ├── mod.rs
│   │   ├── button.rs
│   │   ├── icon_button.rs
│   │   ├── link.rs
│   │   ├── collapse.rs
│   │   ├── divider.rs
│   │   ├── scroll_area.rs
│   │   ├── signature_pad.rs
│   │   ├── chip.rs
│   │   ├── code.rs
│   │   ├── keyboard_key.rs
│   │   ├── spoiler.rs
│   │   ├── watermark.rs
│   │   └── copy_to_clipboard.rs
│   ├── drag_drop/
│   │   ├── mod.rs
│   │   ├── drag_drop.rs
│   │   ├── sortable_list.rs
│   │   ├── resize_handle.rs
│   │   ├── file_drop_zone.rs
│   │   ├── drag_handle.rs
│   │   └── transfer_list.rs
│   ├── charts/
│   │   ├── mod.rs
│   │   ├── line_chart.rs
│   │   ├── bar_chart.rs
│   │   ├── pie_chart.rs
│   │   ├── area_chart.rs
│   │   ├── scatter_chart.rs
│   │   ├── heatmap.rs
│   │   ├── gauge.rs
│   │   └── sparkline.rs
│   ├── virtualization/
│   │   ├── mod.rs
│   │   ├── virtual_list.rs
│   │   ├── virtual_grid.rs
│   │   ├── virtual_table.rs
│   │   └── virtual_tree.rs
│   ├── media/
│   │   ├── mod.rs
│   │   ├── image.rs
│   │   ├── video.rs
│   │   ├── audio.rs
│   │   └── icon.rs
│   └── overlays/
│       ├── mod.rs
│       ├── popconfirm.rs
│       ├── tour.rs
│       ├── spotlight.rs
│       ├── focus_trap.rs
│       ├── portal.rs
│       ├── visually_hidden.rs
│       ├── keyboard_shortcut.rs
│       └── ripple.rs
│
├── styled/                   # 样式变体（预设外观），通过 ctrl_style! 生成
│   ├── mod.rs
│   ├── layout/               # 与 primitives 分类一一对应
│   │   ├── mod.rs
│   │   └── ... (button.rs 等，每个文件调用 ctrl_style! 定义样式组件)
│   ├── form/
│   │   ├── mod.rs
│   │   └── ...
│   ├── data_display/
│   ├── feedback/
│   ├── navigation/
│   ├── general/
│   ├── drag_drop/
│   ├── charts/
│   ├── virtualization/
│   ├── media/
│   └── overlays/
│
├── components/               # 复合业务组件
│   ├── mod.rs
│   ├── data_grid.rs
│   ├── form.rs               # 集成 use_form 的高阶表单组件
│   ├── editor.rs             # 富文本编辑器
│   ├── file_manager.rs       # 示例：文件管理器
│   └── page_templates/
│       ├── mod.rs
│       ├── page_layout.rs
│       ├── dashboard_layout.rs
│       ├── auth_layout.rs
│       ├── landing_page.rs
│       ├── settings_layout.rs
│       ├── wizard.rs
│       ├── shell.rs
│       └── blank.rs
│
├── animation/                # 独立动画组件层
│   ├── mod.rs
│   ├── motion.rs
│   ├── transition.rs
│   ├── animate_presence.rs
│   ├── stagger.rs
│   └── lazy_motion.rs
│
├── theme/                    # 主题系统
│   ├── mod.rs
│   ├── provider.rs           # Theme 组件
│   ├── tokens.rs             # DesignTokens 默认值
│   ├── ocean.rs              # Ocean 主题预设
│   └── forest.rs             # Forest 主题预设
│
├── platform/                 # 平台适配器实现
│   ├── mod.rs                # 根据 feature flag 暴露对应平台
│   ├── web.rs                # Platform for Web (Wasm)
│   ├── desktop.rs            # Platform for Desktop (WebView)
│   ├── ssr.rs                # Platform for SSR (no-op)
│   └── mobile.rs             # Platform for Mobile (future)
│
├── i18n/                     # 国际化
│   ├── mod.rs
│   ├── locale.rs             # Locale 结构体与上下文
│   └── resources/
│       ├── en.rs
│       ├── zh_CN.rs
│       └── ...
│
├── utils/                    # 公共声明宏和纯函数
│   ├── mod.rs
│   ├── classnames.rs         # classnames! 宏
│   ├── style.rs              # style! 宏
│   └── on_event.rs           # on_event! 辅助宏
│
└── prelude.rs                # 常用项全局导入（组件、hooks、类型）
```

---

## 过程宏 crate：`ctrl-macros`

```
ctrl-macros/
├── Cargo.toml
└── src/
    ├── lib.rs                # 声明过程宏：ctrl_props, ctrl_style, ctrl_icons
    ├── props.rs              # #[ctrl_props] 实现
    ├── style.rs              # ctrl_style! 实现
    └── icons.rs              # ctrl_icons! 实现
```

---

## Feature Flags 设计（`ctrl/Cargo.toml` 节选）

```toml
[features]
default = ["styled", "components"]
full = ["primitives", "styled", "components", "animation", "ssr", "desktop", "hooks-full", "macros"]

# 分层控制
primitives = []               # 仅无样式基元
styled = ["primitives"]       # 预设样式（依赖 primitives）
components = ["styled"]       # 复合组件（依赖 styled）
animation = ["primitives"]    # 动画组件

# 平台
ssr = []                      # 引入 SSR 平台适配
desktop = []                  # 引入桌面平台适配

# 钩子子集（可按需引入）
hooks-signal = []
hooks-effect = []
hooks-form = []
# ... 类似，或者直接用一个 hooks-full 全包含

# 宏
macros = ["ctrl-macros"]
```

用户使用：
```toml
ctrl = { version = "0.1", features = ["full", "ssr"] }
# 或极细粒度
ctrl = { version = "0.1", features = ["primitives", "hooks-signal", "hooks-form"] }
```

---

## 模块化导入示例

```rust
// 典型应用入口
use ctrl::prelude::*;

// 或者显式导入
use ctrl::primitives::button::Button as HeadlessButton;
use ctrl::styled::button::Button;
use ctrl::hooks::{use_signal_sync, use_toggle};
use ctrl::core::Color;
use ctrl::animation::Motion;
use ctrl::theme::Theme;
```

---

## 设计总结

这种目录结构为 Ctrl 的长期演进奠定了坚实基础：

- **可维护性**：每个组件/钩子独立文件，职责单一，修改一个不影响其他。
- **可测试性**：单元测试可以紧邻对应文件（`#[cfg(test)] mod tests`），或放在 `tests/` 目录中。
- **可扩展性**：新增一个组件只需在对应分类下新建文件，并在 `mod.rs` 中声明，无需修改其他模块。
- **按需编译**：Feature flags 让用户可以为桌面端剔除所有 DOM 相关代码，或为嵌入式场景只保留 Headless 原语。
- **社区友好**：贡献者可以轻松找到想改进的组件位置，第三方也可以通过同样的目录约定发布扩展 crate。

Ctrl 的文件结构不仅是代码的容器，更是其“分层架构”和“行为样式分离”哲学的直接物理映射。















## ==流行组件库的设计理念==

以下是对 **Element UI / Plus、Ant Design、Material UI、Naive UI** 五大主流 UI 库的深度分析报告，从设计理念、架构设计、工程化与规范化三个维度进行横向对比，并提炼出对 **Ctrl** 的启示。

---

## 一、核心设计理念对比

| 维度              | Element UI / Plus            | Ant Design                          | Material UI                            | Naive UI                                       |
| ----------------- | ---------------------------- | ----------------------------------- | -------------------------------------- | ---------------------------------------------- |
| **驱动范式**      | 声明式模板（Vue）            | 声明式 JSX（React）                 | 声明式 JSX（React）                    | 声明式 JSX（Vue/React 双版本）                 |
| **设计语言**      | 自研「Element 风格」简洁实用 | 企业级「Ant Design 设计体系」       | 严格遵循 Google Material Design 3 规范 | 自研「轻奢」风格，注重密度与动效               |
| **核心原则**      | 一致性、反馈、效率、可控     | 自然、确定、意义、生长              | 材质隐喻、大胆图形、有意义动效         | 性能优先、类型安全、Tree-shaking               |
| **用户对象**      | 中后台开发者                 | 企业级中后台、复杂场景              | 跨平台（Web/Mobile）所有开发者         | 注重性能与自定义的 Vue/React 开发者            |
| **定制自由**      | 较低（SCSS 变量覆盖）        | 高（Design Token + ConfigProvider） | 极高（ThemeProvider + CSS-in-JS）      | 极高（CSS 变量 + ConfigProvider + 原生 props） |
| **无障碍 (A11y)** | 基础支持                     | 良好（符合 WCAG）                   | 优秀（ARIA 属性全，焦点管理精细）      | 中等（文档较少提及）                           |

**共同趋势**：
- **从“组件库”转向“设计系统”**：Ant Design 最典型，组件是设计语言的可视化表达。
- **Token 化设计**：所有视觉属性都抽象为 Design Tokens，可全局覆盖，实现动态主题。
- **类型安全增强**：TypeScript 深度集成，从 Props 到事件全部类型化（Naive UI 甚至在 Vue 中大量使用泛型）。
- **追求零运行时或低运行时开销**：Naive UI 和 Material UI v5 通过 CSS 变量或静态提取追求高性能。

---

## 二、架构设计分析

### 1. 分层架构（所有库的共性）

```
┌──────────────────────────────┐
│   复合组件 / 业务组件          │  (Table, Form, DataGrid)
├──────────────────────────────┤
│   基础组件 + 变体系统          │  (Button, Input 等，通过 variant/size 切换)
├──────────────────────────────┤
│   底层基元 / 行为组件          │  (如 MUI Base, Antd 内部 rc-* 系列)
├──────────────────────────────┤
│   平台适配 (Web/DOM 抽象)      │  (事件, 焦点, 滚动)
└──────────────────────────────┘
```

- **Ant Design** 的 `rc-*` 系列库（`rc-table`, `rc-select` 等）是典型的 **Headless Primitive**，只管理行为，Antd 负责样式。
- **Material UI** 在 v5 后明确拆分为 `@mui/material` (样式组件) 和 `@mui/base` (无样式行为组件)，与我们 Ctrl 的设计完全同构。
- **Naive UI** 虽然不公开拆分，但内部大量使用 `use-*` 钩子管理行为，组件本身只是渲染层。
- **Element Plus** 也开始分离逻辑与视图（如 `useFocus`, `usePopper` 等 Composables）。

**启示**：Ctrl 的 `Headless Primitives + Styled Variants` 分层已走在正确路径上，可进一步参考 MUI Base 的 **render prop** 和 **slots** 模式给予用户完全控制权。

### 2. 主题与样式引擎

| 库            | 主题方案                        | 优劣                                |
| ------------- | ------------------------------- | ----------------------------------- |
| Element Plus  | SCSS 变量 + CSS 变量 (逐步迁移) | 静态编译，体积小但动态性弱          |
| Ant Design 5  | CSS-in-JS (rc-cssinjs)          | 动态主题极强，零运行时提取静态 CSS  |
| Material UI 5 | Emotion (CSS-in-JS)             | 灵活但运行时开销大，v6 转向静态提取 |
| Naive UI      | CSS 变量 + ConfigProvider       | 动态主题强，无运行时负担，体积极小  |

**共同趋势**：
- **从运行时 CSS-in-JS 转向编译时或 CSS 变量方案**，以消除 JS 开销。
- **Design Tokens 三层结构**：`基础令牌 (颜色/字号) → 语义令牌 (primary, danger) → 组件令牌 (btn-primary-bg)`。

**启示**：Ctrl 的 `ctrl_style!` 宏 + 主题令牌方案应追求 **全静态提取 + CSS 变量兜底**，编译时生成最终样式表，无运行时 JS 参与，符合 Rust 性能哲学。

### 3. 组合模式与组件协议

- **Ant Design** 大量使用 **子组件组合** (`Table.Column`, `Menu.Item`)，也提供 `children` 方式，灵活度最高。
- **Material UI** 强调 **Composition**，所有组件通过 `component` prop 或 `sx` 可替换根元素。
- **Naive UI** 使用 `render-label`、`render-icon` 等 Render Prop 实现高自由度定制。
- **Element Plus** 主要使用 `slots` (Vue 机制) 进行组合。

**启示**：Ctrl 的声明式/函数式双 API、Slots 模式、Render Props 已覆盖这些模式。可以引入类似 MUI 的 `component` prop，允许用户替换组件根元素为自定义类型。

### 4. 状态管理哲学

所有分析库都采用 **“控制 / 非控制双模式”**（Controlled / Uncontrolled），组件既可由外部信号控制，也可内部自治。

**启示**：Ctrl 的 `use_controlled` 钩子完美契合此模式，但需在文档中明确标注每个组件的受控/非受控行为，这是降低心智负担的关键。

---

## 三、工程化与规范化实现

### 1. 代码组织

| 库           | 组织方式                                                     |
| ------------ | ------------------------------------------------------------ |
| Element Plus | monorepo (pnpm workspace)，组件独立 package                  |
| Ant Design   | monorepo，`components/` 下每个组件一个目录，含 `__tests__`, `demo/`, `style/` |
| Material UI  | monorepo，分层 package (`@mui/material`, `@mui/base`, `@mui/system`) |
| Naive UI     | monorepo (lerna)，组件分散在 `src/` 下对应分类               |

**共同点**：
- **monorepo** 管理。
- **每个组件一个目录**，包含组件、样式、单元测试、文档示例。
- **分层发布到 npm**，用户按需安装。

**启示**：Ctrl 用 Rust 的 workspace 同样可以做到分层 crate，通过 Cargo features 替代 npm 分发的粒度控制。

### 2. 文档与开发者体验

- **Ant Design**：交互式代码预览（CodeSandbox）、设计语言说明、组件变体大量演示。
- **Material UI**：每个组件 Props 自动生成 API 表格，大量实时示例，版本迁移指南。
- **Naive UI**：提供主题编辑器，在线调整令牌实时预览，导出配置。
- **Element Plus**：文档与 Vue 生态深度整合，提供脚手架模板。

**共同点**：
- **在线 Playground**，所见即所得。
- **API 文档自动生成**。
- **Design Token 编辑器**逐渐成为标配。

**启示**：Ctrl 规划中的“交互式文档”、“即时主题编辑器”、“在线沙箱”与行业标准一致，应列为高优先级交付。

### 3. 无障碍 (A11y) 规范

- **Material UI** 是标杆：所有交互组件实现完整 ARIA 属性和键盘导航，提供 `FocusTrap`, `VisuallyHidden` 等辅助组件。
- **Ant Design** 5 开始大幅提升 A11y 支持，但早期版本较弱。
- **Naive UI** 支持基本键盘操作，但 ARIA 不完整。
- **Element Plus** 提供键盘导航，但 ARIA 描述较简单。

**启示**：Ctrl 的“声明式无障碍生成”和运行时审计应作为差异化优势，从一开始就严格遵循 **WAI-ARIA 1.2** 规范，并编写自动化测试。

### 4. 测试策略

主流库普遍采用：
- **单元测试** (Jest + Testing Library) 覆盖逻辑行为。
- **E2E 测试** (Cypress/Playwright) 覆盖交互与视觉回归。
- **快照测试** 防止样式意外变更。
- **可访问性自动化测试** (axe-core)。

**启示**：Ctrl 应建立三层测试体系：
1. 基元行为单元测试（纯 Rust 逻辑，不依赖平台）。
2. 样式回归测试（通过浏览器或截图）。
3. A11y 审计测试（集成 axe-core 或等价工具）。

---

## 四、对 Ctrl 组件库的关键启示与补充设计

基于以上分析，Ctrl 已完成的设计高度契合行业最优实践，以下为可进一步强化的点：

### 1. 引入 MUI-like 的 `component` / `as` Prop
允许将任何组件渲染为不同的根元素或自定义组件：
```rust
Button { component: "a", href: "https://...", "Link Button" }
// 或
Button { component: MyCustomComponent, ... }
```
**优势**：极大提升组合灵活性，减少 DOM 层级。

### 2. 加强 Design Token 三层体系与语义化
除基础令牌（颜色、间距），明确定义语义令牌（`color.surface`, `color.text.primary`）和组件令牌（`button.primary.bg`），并在文档中清晰展示，类似 Ant Design 5。

### 3. 完善“受控/非受控”文档标注
在每个组件文档顶部显式标注：
- **受控模式**：通过 `value` + `on_change` 控制。
- **非受控模式**：通过 `default_value` 内部自治。

这是降低心智负担的最直接手段（Ant Design 和 MUI 均如此）。

### 4. 发布可视化 Theme Builder
作为独立工具或文档站点模块，允许开发者在线调整所有令牌、实时预览组件、导出 Rust 代码或 JSON 配置，对标 Naive UI 主题编辑器。

### 5. 从组件到布局的“快捷方式”
除了独立组件，提供类似 Ant Design Pro 的**典型页面模板组合**，Ctrl 已设计 `PageLayout`, `DashboardLayout` 等，这是中后台场景的强需求。

### 6. 完整的 ARIA 测试套件
用 Rust 编写单元测试或 wasm-bindgen 测试，自动验证每个组件的 ARIA 属性完整性与键盘交互，确保 Ctrl 在无障碍上达到 MUI 级别。

---

## 五、总结对比：Ctrl 与主流库的定位

| 特性     | Element Plus | Ant Design       | Material UI      | Naive UI   | **Ctrl (目标)**                   |
| -------- | ------------ | ---------------- | ---------------- | ---------- | --------------------------------- |
| 语言     | JS/TS        | JS/TS            | JS/TS            | JS/TS      | **Rust**                          |
| 范式     | Vue          | React            | React            | Vue/React  | **Dioxus (类 React)**             |
| 样式方案 | SCSS/CSS变量 | CSS-in-JS (静态) | Emotion (迁移中) | CSS 变量   | **编译时静态 CSS + 令牌**         |
| 分层     | 部分分离     | rc-* 基础层      | @mui/base        | 内部 hooks | **完整 Headless/Styled 分层**     |
| A11y     | 基础         | 良好             | 优秀             | 中等       | **自动化生成 + 审计（目标优秀）** |
| 主题编辑 | 无官方       | 无官方           | 无官方           | 有         | **内置官方 Theme Builder**        |
| 类型安全 | TS           | TS               | TS               | 强 TS      | **Rust 编译时保证**               |

**Ctrl 的独特优势**：
- **性能**：编译时优化 + 零运行时样式 + 细粒度信号更新。
- **安全性**：所有权系统杜绝 UI 状态竞态。
- **跨平台**：同一 Rust 代码驱动 Web、桌面、移动端。
- **开发体验**：编译器作为文档，宏消除样板。

**Ctrl 应跟进补齐的**：
- 更丰富的动画与过渡系统（目前只有基础框架）。
- 从组件到场景的模板生态（可后期由社区贡献）。
- 内置的可视化调试工具（对标 React DevTools）。

Ctrl 已在设计层面全面对齐甚至超越主流 UI 库的架构思想，加上 Rust 语言本身的优势，有望成为下一代 UI 组件库的标杆。















## ==跨平台适配==

## Ctrl 跨平台深度适配设计

Ctrl 是 Dioxus 生态的跨平台 UI 组件库，覆盖 **Web、桌面 (Desktop)、移动端 (Mobile)** 三大场景。  
“跨平台”不等于“一稿通发”——**同一组件在不同设备上应当拥有符合其交互范式、屏幕尺寸、输入方式的特化表现**，同时保持 API 和行为逻辑的统一。

### 一、核心适配理念

| 理念                                             | 说明                                                         |
| ------------------------------------------------ | ------------------------------------------------------------ |
| **一套 Props，多端渲染**                         | 组件的逻辑 Props（如 `value`、`on_click`）完全统一；视觉 Props（如 `size`、`variant`）允许响应式变化或平台缺省值不同。 |
| **行为跨平台共享，样式平台微调**                 | Headless Primitives 层零改动；Styled Variants 根据 `Platform` 和 `Breakpoint` 输出不同的样式预设。 |
| **用 `Platform` trait 和 `use_breakpoint` 驱动** | 组件内部通过平台信息和断点信息决定具体渲染结果，而非硬编码平台判断。 |
| **输入方式自适应**                               | 桌面优先键鼠与精确点击，移动端优先触摸、滑动手势、大点击区域。 |
| **布局优先采用弹性与断点**                       | `Flex`、`Grid` 组件原生支持响应式断点配置，移动端倾向于单列堆叠、底部导航。 |
| **性能深度优化**                                 | 移动端默认启用虚拟滚动、更激进的懒加载，减少重绘和 Wasm 体积。 |

---

### 二、平台差异与适配策略

#### 2.1 屏幕与布局

- **桌面 (≥1024px)**：多列布局、侧边栏常驻、悬浮交互；可容纳复杂控件（如大表、图表仪表盘）。
- **平板 (768-1023px)**：可并排展示两列，导航可折叠为汉堡菜单，弹出层更常用 `Drawer`。
- **手机 (<768px)**：单列布局，底部导航栏替代侧边栏，列表项采用全宽触摸卡片，对话框和操作表采用全屏或底部弹出。

**Ctrl 实现方式**：
- `use_breakpoint()` 返回当前断点枚举 (`xs`, `sm`, `md`, `lg`, `xl`)。
- 组件 Props 如 `columns`, `layout`, `placement` 可以接受 `Responsive<T>`，例如：
  ```rust
  columns: Responsive::new(4)       // 默认 4 列
      .set(Breakpoint::Md, 3)       // 平板 3 列
      .set(Breakpoint::Sm, 2)       // 手机 2 列
  ```
- 页面模板 `Shell` 在移动端会自动将 `Sidebar` 隐藏并通过 `Drawer` 展示，`Navbar` 内显示汉堡图标。

#### 2.2 输入与交互

| 交互类型   | 桌面/Web                               | 移动端                                                    |
| ---------- | -------------------------------------- | --------------------------------------------------------- |
| **点击**   | 鼠标悬停效果、右键菜单 (`ContextMenu`) | 无悬停，长按触发上下文菜单，点击区域自动扩至最小 44x44px  |
| **选择**   | 常用 `Select` 下拉或 `Combobox`        | 优先使用底部弹出 `ActionSheet` 或原生滚轮选择器           |
| **拖拽**   | 支持鼠标拖拽排序、文件拖放             | 拖拽需要长按触发，文件上传调用系统相册/文件管理器         |
| **对话框** | 居中模态 `Dialog`                      | 底部弹出 `Dialog` (默认 `placement: bottom`) 或全屏对话框 |
| **提示**   | `Tooltip` 悬停显示                     | 无悬停，信息用 `Popover` 点击触发或直接内联展示           |
| **导航**   | 侧边栏或顶部导航                       | 底部 `TabBar` 导航，支持滑动手势                          |

**Ctrl 实现方式**：
- 所有可交互元素的最小触摸尺寸通过平台适配器 `Platform::touch_min_size()` 动态获取，在移动端自动变大。
- `Dialog`、`Drawer` 的默认 `placement` 属性支持 `auto`，根据平台和屏幕宽度自动选择最佳方向。
- 提供 `LongPress` 事件钩子 `use_long_press`，在移动端用于触发上下文菜单。
- `ScrollArea` 支持 `momentum` 和 `bounce` 效果（通过平台适配器调用原生滚动特性）。

#### 2.3 视觉密度与字体

- **桌面**：标准密度，字号 14-16px，组件内边距约 8-12px。
- **平板**：密度中等，字号保持不变或略减。
- **手机**：紧凑密度（但触摸目标不减小），字号稍大以确保可读性（16px+），卡片间距加大避免误触。

**Ctrl 实现方式**：
- Design Tokens 中定义 `density` 变量（`comfortable`, `compact`, `spacious`），由 `Theme` 根据平台自动预设，也可手动覆盖。
- 尺寸相关 Token 使用 `calc()` 或比例值，例如 `button-padding-x: max(12px, 10% of parent)`。

#### 2.4 动画与性能

- **桌面**：丰富的过渡动画（如 `Motion`, `Stagger`），复杂阴影和模糊效果。
- **移动端**：简化动画（`reduce-motion` 时直接关闭），阴影用简单边框代替，避免重排重绘。

**Ctrl 实现方式**：
- 通过 `use_platform().performance_tier()` 获取当前设备能力（high / medium / low），组件内部自动降低动画复杂度或关闭非必要效果。
- `LazyMotion` 按需加载动画模块，移动端默认仅加载基础动画集。
- 虚拟列表、懒加载组件在移动端默认开启，且 `overscan` 值调小以节省内存。

---

### 三、核心组件的多端差异化设计

#### 3.1 Button / IconButton
- 移动端自动使用 `size: "lg"` 确保触摸友好，文字按钮保留但间距加大。
- `IconButton` 在移动端自动添加背景色环以扩大视觉热点。

#### 3.2 Dialog / Modal
- Props 新增 `full_screen` 和 `placement` 支持 `bottom`、`center`、`auto`。
- 移动端默认 `auto` → 小屏底部弹出，大屏居中，且关闭按钮更大。

#### 3.3 Table
- 桌面端：标准表格，支持固定列、多选、排序。
- 移动端：自动切换为 **响应式卡片模式**（`responsive: true`），每行渲染为一张 `Card` 列表，避免横向滚动。该行为通过 `Table` 的 `responsive` prop 或 `use_breakpoint` 自动控制。

#### 3.4 Form / Input
- 移动端 `Input` 和 `Textarea` 自动调整为全宽，标签浮动或顶对齐。
- `Select` 在移动端触发原生滚轮选择器或自定义底部弹出面板（`ActionSheet`），体验接近原生 App。
- `DatePicker` 和 `TimePicker` 在移动端使用大面板、滑动选择。

#### 3.5 Navigation (Navbar / Sidebar / TabBar)
- 桌面端：`Sidebar` 常驻，`Navbar` 包含 Logo 和全局操作。
- 移动端：`Sidebar` 自动隐藏，`Navbar` 简化为标题和汉堡菜单，底部出现 `TabBar` 组件用于主导航。
- `TabBar` 是新增的移动端专属组件，但也可以跨平台使用。

#### 3.6 Charts
- 桌面端：交互式图表，支持悬停提示、缩放。
- 移动端：自动简化为静态图表或仅支持点击查看详情，避免复杂手势冲突。

---

### 四、基于 Platform Trait 的深度适配实现

`Platform` trait 是跨平台适配的核心抽象，它除了基本的事件和焦点，还定义了以下方法：

```rust
pub trait Platform {
    // 基础
    fn input_mode(&self) -> InputMode;          // Touch, Mouse, Hybrid
    fn screen_size(&self) -> Size;              // 逻辑像素
    fn safe_area_insets(&self) -> EdgeInsets;   // 刘海屏、底部指示条安全区
    
    // 能力
    fn performance_tier(&self) -> PerformanceTier;
    fn supports_hover(&self) -> bool;
    fn supports_3d_transform(&self) -> bool;
    
    // 原生交互
    fn show_native_date_picker(&self, config: DatePickerConfig) -> Pin<Box<dyn Future<Output = Option<Date>>>>;
    fn show_native_action_sheet(&self, options: Vec<String>) -> ...;
    
    // 移动端特性
    fn haptic_feedback(&self, style: HapticStyle);   // 触觉反馈
    fn set_scroll_bounce(&self, enable: bool);        // iOS 弹性滚动
}
```

**组件适配伪代码示例**：

```rust
fn DatePicker(props: DatePickerProps) -> Element {
    let platform = use_platform();
    
    if platform.input_mode() == InputMode::Touch && props.use_native.unwrap_or(true) {
        // 移动端优先调用原生控件
        let on_change = props.on_change.clone();
        use_effect(move || {
            spawn(async move {
                if let Some(date) = platform.show_native_date_picker(config).await {
                    on_change.call(date);
                }
            });
        });
        // 渲染一个触发按钮
        rsx! { Button { on_click: move |_| {}, "选择日期" } }
    } else {
        // Web/桌面端使用自定义面板
        rsx! { DatePickerPanel { ..props } }
    }
}
```

---

### 五、组件库构建时的 Feature Flag 策略

为了不增加不必要的体积，移动端特有的组件和适配逻辑通过 Cargo features 控制：

```toml
[features]
full = ["desktop", "mobile"]
desktop = ["table", "context_menu", "chart_interaction", "virtualization"]
mobile = ["tab_bar", "action_sheet", "native_pickers", "touch_gestures", "mobile_density"]
```

用户可以为纯移动项目只引入 `mobile` 特性，以减小编译体积。

---

### 六、响应式示例：`Shell` 模板的动态布局

Ctrl 的 `Shell` 页面模板在不同设备上的行为：

```rust
pub fn Shell(props: ShellProps) -> Element {
    let breakpoint = use_breakpoint();
    let is_mobile = breakpoint < Breakpoint::Md;
    let mut drawer_open = use_signal(|| false);

    rsx! {
        div { class: "shell",
            Navbar {
                logo: props.logo,
                actions: props.actions,
                on_menu_click: if is_mobile { Some(move |_| drawer_open.set(true)) } else { None },
            }
            if is_mobile {
                Drawer {
                    open: drawer_open(),
                    on_close: move |_| drawer_open.set(false),
                    placement: Placement::Left,
                    props.sidebar
                }
            } else {
                Sidebar { collapsed: false, props.sidebar }
            }
            main { class: "content", props.children }
            if is_mobile {
                TabBar { items: props.tab_items, .. }
            }
        }
    }
}
```

此模板完美展示了：**同一组件 `Shell`，一套 API，通过 `use_breakpoint` 和条件渲染，在移动端自动切换为 Drawer + TabBar 结构，桌面端则保持侧边栏常驻。** 用户代码无需任何修改，Ctrl 内部处理好所有平台差异。

---

### 七、总结

Ctrl 的跨平台适配不是简单的“等比缩放”，而是通过 **响应式断点、平台能力检测、组件自适应渲染** 三层机制，让每个设备都获得最自然、最高效的交互体验：

- **桌面**：丰富、精确、多窗口，充分发挥键鼠和大屏优势。
- **手机**：触摸优先、操作热区放大、导航简化、动画克制，贴近原生 App。
- **平板**：折中方案，兼顾手势与键盘，灵活布局。

所有这些适配细节都封装在 Ctrl 的组件内部，开发者只需关心业务逻辑，用同一套 Rust 代码就能产出真正专业的跨平台应用。





















## ==官网相关==

## Ctrl 官网：用 Ctrl 构建 Ctrl，让每一个像素都成为组件能力的证明

Ctrl 官网不仅是一份文档或宣传页，它本身就是一个**全功能、跨平台、生产级的 Dioxus 应用**，完全使用 Ctrl 组件库构建。我们把官网设计成 Ctrl 的“终极演示项目”——你看到的每一个交互、每一处动画、每一次主题切换，背后都是 Ctrl 的真实组件在运行。它既是文档，也是沙箱，更是组件库的最佳实践。

以下从**自我实现与组件特性展示**的角度，对官网进行深度设计。

---

## 一、官网整体架构：Ctrl App Shell

官网使用 `CtrlProvider` + `Theme` + `Router` 包裹，本身就是 Ctrl 典型应用的骨架：

```rust
fn main() {
    dioxus::launch(app);
}

fn app() -> Element {
    rsx! {
        CtrlProvider {
            Theme { color_scheme: ColorScheme::System, radius: 8.0,
                Router::new(|route| {
                    rsx! {
                        Shell { route }
                    }
                })
            }
        }
    }
}
```

- `CtrlProvider` 注入全局配置和国际化。
- `Theme` 提供 Design Tokens，官网所有视觉元素都与组件库使用同一套令牌。
- `Shell` 是页面模板，包含导航栏、侧边栏、内容区和页脚，对应 Ctrl 的 `Shell` 页面模板组件。

**特性展示点**：用户打开官网，默认就见到了一个由 Ctrl 搭建的应用骨架，且可立即通过右侧面板切换亮/暗/系统主题，验证 `Theme` 和 `ColorScheme` 的实时响应能力。

---

## 二、首页区块的组件化解构

### 1. 导航栏（`Navbar`）

使用 `Navbar` 组件构建顶部导航，包含：

- **Logo**：`Avatar` 或 `Icon` 展示 Ctrl 标识。
- **导航链接**：`Menu` (horizontal mode)，使用 `Link` 组件跳转。
- **搜索框**：`Input` 组件配置前缀图标，绑定 `on_change` 实现过滤，配合 `CommandPalette` 提供 Cmd+K 全局搜索。
- **主题切换按钮**：`IconButton` 点击后调用 `use_color_scheme` 切换模式。
- **GitHub 信息**：`Badge` 显示星星数，`Button` 跳转。

**组件特性展示**：
- `Navbar` 在移动端自动折叠为汉堡菜单，展示响应式能力。
- `CommandPalette` 展示异步模糊搜索和键盘导航。
- `IconButton` 与 `Ripple` 集成，点击波纹效果自然，符合 Material 直觉。
- 使用 `Affix` 组件使导航栏固定在顶部，滚动时添加阴影（通过 `use_scroll` 监听滚动位置控制 `shadow` 令牌）。

### 2. 英雄区（`Flex` + `Motion` + `Code` + `Button`）

英雄区用 `Container` 居中，内部 `Flex` 分两栏：

- 左栏：动态文字标题、副标题、CTA 按钮组。文字标题中的“Ctrl”使用 `Motion` 组件不断变化颜色或轻微浮动，展示 `Motion` 的无缝动画能力。
- 右栏：一个实时代码示例卡片 (`Card`)，内含 `Code` 组件高亮 Rust 代码，旁边有 `CopyToClipboard` 按钮，点击后触发 `Toast` 提示“复制成功”。代码块下方有一个**真实的 `Button` 组件**渲染出来，并且点击有动画（`Ripple` 效果），证明示例代码就是当前页面正在运行的代码。

**组件特性展示**：
- `Motion` 的声明式动画。
- `Code` 组件的 Rust 语法高亮和行号。
- `Toast` 的命令式调用（通过 `use_toast().show(...)`）。
- `Button` 的 `variant` 和 `loading` 状态可切换展示。

### 3. 核心特性卡片（`Grid` + `Card` + `Stagger`）

使用 `Grid` 响应式布局（`columns` 随视口宽度变化），每个特性放入 `Card` 组件中。卡片从页面下方进入时，使用 `Stagger` 和 `Motion` 实现逐个浮入的交错动画。

**组件特性展示**：
- `Grid` 的 `areas` 或 `columns` 响应式配置（使用 `use_breakpoint` 动态调整）。
- `Stagger` + `Motion` 的动画编排。
- `Card` 的插槽：`Card.Cover` 放图标，`Card.Content` 放描述，`Card.Actions` 放了解更多按钮。

### 4. 组件实时演示墙（`Carousel` + 信号驱动的全功能演示）

这一区域是官网的视觉焦点：放置一个 `Carousel` 或 `Tabs` 组件，每一页都是一个**真实的交互式组件示例**，而不是静态截图。例如：

- 第一页：一个可排序、分页的 `Table`，数据通过 `use_resource` 异步获取模拟数据。
- 第二页：一个带有拖拽排序的 `SortableList`，可以真正拖拽项。
- 第三页：一个 `Dialog` 嵌套 `Form`，可以打开对话框并提交表单。
- 第四页：一个 `Chart` (如 `AreaChart`)，数据随时间实时更新（`use_interval` 驱动）。

**组件特性展示**：
- `Table` 的虚拟滚动、排序、筛选功能。
- `SortableList` 的拖拽动画和 `DragHandle` 的自定义。
- `Dialog` 的声明式与函数式调用对比，展示双范式。
- `Chart` 的信号驱动更新，展示响应式图形。
- 整个区域通过 `use_signal` 控制轮播索引，体现信号作为应用状态核心。

### 5. 主题预览切换器（`Theme` 局部覆盖 + 表单控件）

这是一个关键的互动模块：用户可以通过一系列 `Slider`、`ColorPicker`、`Select` 调整主题令牌（主色、圆角、字体大小等），下方一排 **真实的 Ctrl 组件**（Button, Input, Card, Badge 等）会实时响应变化。

**实现方式**：
- 使用 `Theme` 组件的局部作用域功能，将调整后的令牌 `provide_context` 给预览区域。
- 调整面板本身用 `Slider` (控制圆角大小)、`ColorPicker` (控制主色)、`Switch` (开关暗黑模式) 等 Ctrl 表单组件构建。
- 这完美展示了 **`Theme` 的动态性和令牌驱动**，以及表单组件的受控模式。

### 6. 平台支持展示（`Tabs` + 模拟环境）

用 `Tabs` 切换三个标签页：Web、Desktop、Mobile。每个标签页内部展示一个不同平台下的屏幕截图或实时渲染的比较（甚至可以嵌入 iframe 或使用 `Resizable` 容器模拟手机屏幕）。

---

## 三、文档系统的组件化构建

文档页面使用 `Splitter` 或 `Sidebar` + `Content` 布局：

- **左侧导航**：使用 `Tree` 组件呈现组件分类树，每个节点可折叠，支持路由跳转（`Link`）。`Anchor` 组件监听右侧滚动，高亮当前章节。
- **右侧内容**：使用 `ScrollArea` 包裹，内部有大量使用 Ctrl 组件构建的示例和表格。
- **代码示例块**：每个示例都是一个 `Card`，包含 `Code` 展示代码和 `Button` 控制预览。预览区使用 `if` 条件渲染，用 `Switch` 或 `Button` 切换，实际运行的是真实的 Ctrl 组件。
- **API 表格**：使用 `Table` 组件自动展示 Props，支持排序和搜索（如搜索属性名）。
- **可访问性说明**：每个组件的文档底部有一个内嵌的 `Alert` 组件，显示自动化审计结果（绿色通过或橙色建议），这需要预先审计后静态展示或通过模拟屏幕阅读器输出。

**特性展示**：
- `Tree` 组件的异步加载（当文档庞大时）。
- `Anchor` 的滚动监听和高亮。
- `Table` 的分页和筛选能力。
- `Alert` 的多种类型。

---

## 四、组件游乐场：Ctrl 编辑 Ctrl

游乐场页面是整个官网的“王炸”。它本身是一个复杂的 Ctrl 应用：

- **代码编辑器**：可以集成 CodeMirror 等（通过 `use_element_ref` 和 JS 互操作），但更彻底的方式是用 `Textarea` 组件提供一个基础编辑区（高亮由 `Code` 组件渲染到旁边的预览区）。不过为了完整性，可能仍需第三方编辑器，但外壳和交互由 Ctrl 完成。
- **顶部工具栏**：`Select` 选择示例模板，`Button` 运行、重置，`Switch` 切换自动编译。
- **输出预览区**：通过 `Portal` 将编译后的 Wasm 应用渲染在指定容器内，实际上这就是一个嵌套的 Dioxus 应用，使用的也正是 Ctrl 组件。
- **错误面板**：使用 `Alert` 组件动态显示编译错误，可关闭，支持展开详细堆栈。
- **分享功能**：`CopyToClipboard` 复制分享链接，触发 `Toast`。

**特性展示**：
- `Portal` 的高级用法。
- `use_mutation` 或 `use_resource` 处理异步编译请求。
- `Alert` 的动态绑定和关闭。
- 整个页面是 Ctrl 表单和反馈组件的集中检阅。

---

## 五、主题编辑器：用 Ctrl 设计 Ctrl

主题编辑器 100% 使用 Ctrl 的表单组件构建，是表单类和数据展示类组件的大集合。

**布局**：使用 `Splitter` 划分为左（控制面板）、中（预览）、右（代码输出）三栏，每栏可拖拽调整大小。

**控制面板**：
- 使用 `Accordion` (Collapse) 分组令牌类别（颜色、排版、形状等）。
- 内部充满 `ColorPicker`、`Slider`、`Input`、`Select`、`Switch`。
- 每个控件都是受控模式，信号驱动预览区更新。

**预览区**：
- 展示一套固定的“组件展板”，包含从 Button 到 Table 的关键组件。
- 使用 `Grid` 排列，每个组件示例都是一张小卡片。
- 所有预览组件都继承当前调整的 `Theme` 上下文，因此调整令牌时实时生效。

**代码输出区**：
- 使用 `Code` 组件实时显示生成的 Rust 主题配置代码。
- `CopyToClipboard` 一键复制。

**特性展示**：
- 大量表单组件的受控/非受控混合使用。
- `Splitter` 可拖拽布局。
- `Collapse` 手风琴模式。
- 动态主题上下文覆盖。
- 这是证明 Ctrl 可以实现复杂设计工具的最佳证据。

---

## 六、生态与博客页面

**生态页面**：
- 项目展示使用 `Masonry` 瀑布流布局，每张卡片是一个社区项目，包含 `Image`、`Tag`、`Link`。
- 项目分类过滤使用 `Menu` 或 `Tabs`，配合 `use_search_params` 同步 URL。
- 分页使用 `Pagination` 或 `InfiniteScroll`。

**博客页面**：
- 文章列表使用 `Timeline` 垂直展示，左边是日期，右边是标题和摘要。
- 文章详情页使用 `Typography` 风格排版（`Container` 限制宽度），内嵌 `Code`、`Image`、`Alert` 等组件丰富内容。
- 加载中状态使用 `Skeleton` 骨架屏。

---

## 七、跨组件交互动效与“活着的”网站

为了让官网“活”起来，我们会设计一些全局的、由 Ctrl 功能驱动的微交互：

- **滚动进度条**：页面顶部的细线 `Progress` 组件，通过 `use_scroll` 信号驱动百分比。
- **返回顶部按钮**：使用 `BackTop` 组件，带平滑动画（`Motion`）。
- **快捷键提示**：当用户按下 Ctrl+K 打开命令面板时，`KeyboardShortcut` 组件处理事件，`CommandPalette` 弹出。
- **右键菜单**：在组件演示区域右键点击，会出现 `ContextMenu`，提供“查看源码”、“在新窗口打开”等操作。
- **页面离开保存**：主题编辑器和游乐场状态自动通过 `use_persisted_signal` 保存到本地存储，下次访问恢复。

---

## 八、开源与贡献：官网即模板

Ctrl 官网的全部源码将在 GitHub 开源，作为一个 **官方示例项目**。开发者可以直接 `git clone` 官网代码，运行它，并学习如何使用 Ctrl 构建复杂的真实应用。官网的目录结构、代码规范、测试策略都将遵循 Ctrl 的最佳实践，成为“活”的贡献指南。

---

通过上述设计，Ctrl 官网不再是传统意义上的文档站点，而是**一个完全由 Ctrl 组件库驱动的交互式体验平台**。访问者每滚动一次页面、每点击一个按钮、每切换一次主题，都在亲身体验 Ctrl 的能力。这种“用 Ctrl 展示 Ctrl”的策略，不仅带来了极致的说服力，也确保了 Ctrl 库自身的质量——因为官网的构建过程本身就是对组件库最严苛的测试。









## ==其他==

在前面我们已全面覆盖了 Ctrl 的核心设计、组件体系、工具函数、目录架构、官网设计和跨平台适配。作为设计方案的完整收尾，我再补充以下几个关键维度，确保 Ctrl 从“优秀设计”迈向“可落地的完整工程体系”。

---

## 一、测试策略与质量保障

### 1. 分层测试体系

Ctrl 的每一层都应有对应的测试策略，确保质量从底层到上层全面覆盖：

| 测试层             | 测试对象                                            | 测试工具/方法                                      | 目标覆盖率    |
| ------------------ | --------------------------------------------------- | -------------------------------------------------- | ------------- |
| **单元测试**       | Hooks 逻辑、状态机、工具函数                        | `cargo test` + 纯 Rust 断言                        | ≥ 90%         |
| **行为测试**       | Headless Primitives 的交互逻辑、键盘导航、ARIA 属性 | `cargo test` + 模拟事件                            | ≥ 85%         |
| **样式回归测试**   | Styled Variants 的视觉输出                          | 截图对比 (如 `puppeteer`/`playwright` + 图片 diff) | 核心组件 100% |
| **可访问性测试**   | ARIA 属性完整性、屏幕阅读器兼容性                   | `axe-core` 自动化扫描 + 手动测试                   | 所有组件      |
| **跨平台集成测试** | Web/Desktop/Mobile 三端一致性                       | `playwright` 多视口 + 真实设备测试                 | 核心路径      |
| **性能基准测试**   | 渲染性能、内存占用、包体积                          | `criterion` 基准测试 + Lighthouse                  | 每次 PR 检查  |

### 2. 持续集成流水线

```yaml
# GitHub Actions 或类似 CI
on: [push, pull_request]
jobs:
  test:
    - cargo test --all-features
    - cargo clippy -- -D warnings
    - cargo fmt --check
  a11y:
    - 运行 axe-core 扫描所有组件文档页
  visual:
    - 构建 Storybook 或文档站点
    - 截图对比，输出差异报告
  bench:
    - 运行性能基准测试，与上次提交对比
  cross-platform:
    - 在 Linux/Windows/macOS/Android/iOS 模拟器上运行集成测试
```

### 3. 自动化可访问性审计集成

在文档站点的构建过程中，自动对每个组件的示例页面运行 `axe-core`，并将结果（通过/警告/违规）嵌入到文档中。例如：

```
## 可访问性审计结果
- ✅ 键盘导航完整
- ✅ ARIA 属性正确
- ⚠️ 建议为 Dialog 添加 aria-describedby
```

---

## 二、性能基准与优化策略

### 1. 关键性能指标

| 指标                          | 目标值         | 测量方法                    |
| ----------------------------- | -------------- | --------------------------- |
| 首次渲染时间（100 个 Button） | < 16ms         | `criterion` 基准测试        |
| 信号更新到 DOM 刷新延迟       | < 1ms          | 自定义 profiler             |
| 虚拟列表滚动帧率 (10万项)     | ≥ 55fps        | Chrome DevTools Performance |
| Wasm 包体积 (完整组件库)      | < 500KB (gzip) | `twiggy` + `wasm-opt`       |
| 桌面端二进制体积              | < 10MB         | `cargo-bloat`               |
| 内存占用 (空应用)             | < 20MB         | 系统监视器                  |

### 2. 编译时优化

- **`#[inline]`** 标注热点函数（如 `Button` 的样式计算）。
- **Monomorphization 控制**：避免为每个 `Signal<T>` 实例化大量重复代码，使用 trait object 或 `dyn` 减少代码膨胀。
- **条件编译**：通过 feature flags 在移动端剔除桌面端专有组件和动画代码。
- **Wasm 优化**：`wasm-opt -Oz` + LTO + `panic=abort`。

### 3. 运行时优化

- 虚拟列表和虚拟表格默认启用，`overscan` 根据平台动态调整。
- 动画帧与浏览器刷新率同步 (`requestAnimationFrame`)。
- 图表数据变更使用差分更新，而非全量重绘。
- 使用 `use_debounce` 和 `use_throttle` 控制高频事件。

---

## 三、错误处理与开发者体验

### 1. 友好的编译错误信息

`#[ctrl_props]` 宏在编译失败时，应当提供清晰的错误信息和修复建议：

```
error: `Button` requires a `variant` prop
  --> src/app.rs:15:5
   |
15 |     Button { on_click: ..., "Hello" }
   |     ^^^^^^ missing required prop `variant`
   |
   = help: Add `variant: "filled"` to this Button.
   = note: Available variants: "filled", "outlined", "text", "ghost"
```

### 2. 运行时警告（Debug 模式）

在开发模式下输出有帮助的控制台警告：
- “`Dialog` 缺少 `aria-label` 或 `aria-labelledby`，屏幕阅读器用户可能无法理解对话框内容。”
- “`Table` 的 `data` 长度超过 1000，建议启用 `virtual: true` 以优化性能。”

### 3. 开发工具集成

- **CtrlPerf 面板**：在开发模式下叠加在应用上，显示组件树、渲染次数、信号更新热力图。
- **Dioxus DevTools 集成**：与 Dioxus 官方 DevTools 协作，提供 Ctrl 专属的检查面板（如查看当前 `Theme` 令牌值）。

---

## 四、安全性与隐私

### 1. XSS 防护

- Ctrl 默认对所有文本内容进行转义，不直接插入 HTML。
- `Code` 组件的高亮输出经过转义，防止注入。
- 用户传入的 `dangerously_set_inner_html` 必须显式调用，并在文档中警告风险。

### 2. SSR 安全

- 服务端渲染时，`Platform` 的空实现确保不会访问 `window` 或 `document`。
- 水合过程验证客户端与服务端渲染结果一致性，不一致时输出警告并回退到客户端渲染。

### 3. 敏感数据处理

- `use_persisted_signal` 支持可选加密（通过 feature flag `encryption` 启用）。
- `Watermark` 组件支持动态水印，防止截屏泄露。

---

## 五、文档与贡献指南

### 1. 组件开发规范文档

为每个想贡献组件的开发者提供清晰的 checklist：

```markdown
## 新组件贡献检查清单

### 行为层 (Primitive)
- [ ] 实现 `XxxState` 和 `XxxActions`
- [ ] 完整的键盘导航（WAI-ARIA 1.2）
- [ ] 焦点管理（进入/离开/循环）
- [ ] RTL 支持
- [ ] 单元测试覆盖率 ≥ 85%

### 样式层 (Styled)
- [ ] 提供至少 3 种 `variant`
- [ ] 适配 Ocean 和 Forest 主题
- [ ] 响应式断点适配
- [ ] 暗黑模式适配
- [ ] 视觉回归测试截图

### 文档
- [ ] 3+ 个代码示例（基础、进阶、自定义）
- [ ] API 表格完整
- [ ] 受控/非受控标注
- [ ] 可访问性说明
- [ ] 平台兼容性表

### 国际化
- [ ] 所有内置文本使用 `use_translation`
- [ ] 至少提供 en 和 zh_CN 翻译
```

### 2. PR 模板与 CI 自动检查

- PR 模板包含上述 checklist。
- CI 自动运行测试、lint、a11y 扫描、视觉回归，不通过则阻断合并。

---

## 六、发布与版本策略

### 1. 语义化版本（SemVer）

- **主版本 (MAJOR)**：不兼容的 API 变更（如重命名 Props、移除组件）。
- **次版本 (MINOR)**：向后兼容的新功能（新增组件、新 Hook）。
- **修订版 (PATCH)**：向后兼容的 bug 修复。

### 2. 发布渠道

- **稳定版**：通过 crates.io 发布，经过完整测试。
- **预览版**：`alpha.x` / `beta.x`，用于社区试用和反馈。
- **夜间版**：每次合并 main 分支自动构建，供早期采用者测试。

### 3. 弃用策略

- 标记弃用的 API 至少保留一个次版本周期。
- 使用 `#[deprecated]` 属性标注，并提供迁移建议。
- 弃用说明包含替代方案和迁移示例代码。

---

## 七、路线图与里程碑

| 里程碑   | 内容                                                         | 时间预估   |
| -------- | ------------------------------------------------------------ | ---------- |
| **v0.1** | 核心架构、10 个基础组件 (Button, Input, Dialog...)、基本主题、文档站点 | 初始发布   |
| **v0.3** | 扩展到 40+ 组件、动画系统、主题编辑器、Playground            | 社区反馈后 |
| **v0.5** | 120+ 组件、图表、拖拽、虚拟化、移动端适配、i18n              | 功能完善   |
| **v1.0** | API 稳定、完整测试覆盖、性能达标、跨平台一致、企业级可访问性 | 正式发布   |
| **v1.x** | 社区生态（组件市场、插件系统）、更多平台支持 (TUI?)、高级动画 | 持续迭代   |

---

## 八、许可证与治理

### 1. 许可证

- **Ctrl 组件库**：MIT 或 Apache 2.0 双许可（与 Rust 生态一致）。
- **Ctrl 文档与官网**：CC BY 4.0。
- **Ctrl 图标**：MIT（自定义图标），或集成 `dioxus-free-icons` 的对应许可。

### 2. 治理模型

- **核心维护者**：对架构和 API 设计有最终决策权。
- **RFC 流程**：重大变更需提交 RFC 讨论，获得核心团队批准后实施。
- **社区贡献者**：通过 issues、PRs、Discord 参与，遵循行为准则。

---

## 总结

Ctrl 的设计方案现在已构成一份完整、可执行的工程蓝图：

- **组件系统**：120+ 组件，Headless + Styled 分层，声明式/函数式双 API。
- **工具函数**：50+ 非展示型 API，覆盖状态、副作用、动画、持久化、国际化等。
- **架构**：Platform Trait、Design Tokens、编译时静态样式、跨平台深度适配。
- **质量**：分层测试、CI/CD、自动化 A11y 审计、性能基准。
- **开发者体验**：友好编译错误、CtrlPerf 面板、交互式文档、主题编辑器。
- **生态**：模块化目录、Feature Flags、组件市场、贡献指南。
- **治理**：SemVer、RFC 流程、开放许可。

Ctrl 不仅仅是“又一个 Rust UI 库”，它是对“用 Rust 构建跨平台 GUI 应用”这一命题的完整回答。
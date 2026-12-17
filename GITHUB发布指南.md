# 放到 GitHub，让云端帮你编 Windows 包

> 你的电脑上不用装 Rust，也不用守着编译；GitHub 的服务器（Windows 系统）会替你编好，
> 直接把 zip 挂在 Release 里，你把链接发给朋友就行。

---

## 一、准备（只做一次）

1. 注册 / 登录 GitHub：https://github.com
2. 下载 GitHub Desktop（图形界面，不用敲命令）：https://desktop.github.com
3. 安装后打开，登录你的 GitHub 账号。

## 二、把这个文件夹传上去

1. GitHub Desktop 菜单：**File → Add local repository…**
2. 选择解压出来的 `苏一app` 文件夹 → 它会提示「这不是一个 git 仓库」，点 **create a repository**
3. Name 填 `suyi-kaoyan`，点 **Create repository**
4. 右上角点 **Publish repository**
5. 弹窗里**把「Keep this code private」的勾去掉**（公开仓库才能让朋友直接下载、Actions 也免费不限量）
6. 点 **Publish repository**，等它上传（约 80MB，几分钟，进度条在顶部）

## 三、让它自动编译

1. 打开 `https://github.com/你的用户名/suyi-kaoyan`
2. 点上方 **Actions** → 左边列表点「打包 Windows 版」
3. 右边点 **Run workflow** → 绿色按钮 **Run workflow**
4. 等 10～20 分钟（第一次要装工具，最慢；之后会快很多）
5. 刷新页面，出现绿色对勾就是成功

## 四、拿成品、发给朋友

1. 打开仓库首页右侧 **Releases**（或直接 `https://github.com/你的用户名/suyi-kaoyan/releases`）
2. 下载这两个文件之一：
   - `苏一考研政治_1.0.0_绿色版.zip` —— 解压即用，推荐给朋友
   - `苏一考研政治_1.0.0_安装包.exe.zip` —— 解压后双击安装
3. 把 Release 页面链接发给朋友，他自己点下载就行

> 也可以点 **Actions → 最近一次成功 → 页面底部 Artifacts → windows-package**，
> 那里也有一份（需要登录 GitHub 才能下；给朋友用 Release 链接更方便）。

## 五、以后更新内容怎么办

1. 改 `data/` 里的东西（加题目、换页面图、改讲义 JSON）
2. GitHub Desktop 左下角写一句 summary（比如「加毛中特 40 题」）→ **Commit to main** → 右上 **Push origin**
3. 回到 Actions，再点一次 **Run workflow**
4. 新版本会生成新的 Release

## 六、几个注意

- 仓库公开 = 源码和题库别人都能看到、能复制。如果介意，就保持 private；private 仓库每月有 2000 分钟免费额度，一次构建约 15 分钟，够跑一百多次。
- 单个文件不能超过 100MB。现在最大的是单张页面图（约 0.5MB），没问题。以后别塞整本 PDF 进仓库。
- Release 里的 zip 会一直留着，可以放心分享链接。
- 想给网页版也做个在线地址，可以在仓库 **Settings → Pages** 里选 main 分支根目录，
  但它读不到 `data/` 里的图片，网页版还是用之前那个在线链接更稳。

---

## 附：本仓库结构

```
suyi-kaoyan/
├ .github/workflows/build.yml   云端自动编译脚本
├ ui/index.html                 界面
├ data/                        页面图 141 张 + 题库 + 讲义（唯一的源数据）
├ src-tauri/                   Rust 外壳与打包配置
├ 打包绿色版.bat / 一键打包.bat   自己电脑上编的时候用
└ GITHUB发布指南.md             本文件
```

---

# 只用网页版（不装 GitHub Desktop）怎么做

## 1. 建仓库
打开 https://github.com/new → Repository name 填 `suyi-kaoyan` → 选 **Public** → 勾 **Add a README file**（随便有没有都行）→ Create repository。

## 2. 先把多余的文件夹删掉
上传前在你电脑上检查 `苏一app` 文件夹里**不要有**这两个（网页上传会把拖进去的东西全部传上去，`.gitignore` 不生效）：
- `src-tauri\resources\data`（编译时生成的副本，75MB）
- `输出\`、`绿色版\`、`src-tauri\target\`

有就删掉。

## 3. 上传
1. 仓库首页点 **Add file → Upload files**
2. 打开资源管理器，进入 `苏一app` 文件夹，`Ctrl+A` 全选（`data`、`ui`、`src-tauri`、`使用说明.txt`、`.github` 都要）→ 直接**拖进网页的上传框**
3. 等进度条走完（约 80MB，网速慢的话几分钟），底部写一句「首次上传」→ 点 **Commit changes**

> `.github` 是隐藏文件夹：资源管理器里点「查看 → 显示 → 隐藏的项目」才看得见，一定要带上，不然不会自动编译。
> 如果拖整个文件夹失败，就分几批传：先传 `ui`，再传 `src-tauri`，最后传 `data`（`data` 里的 `页面` 文件夹可以整包拖）。

## 4. 跑编译
仓库页 → **Actions** → 左边「打包 Windows 版」 → 右边 **Run workflow** → 绿色按钮。
10～20 分钟后出现绿色对勾。

## 5. 拿成品
仓库首页右侧 **Releases** → 下载 `苏一考研政治_1.0.0_绿色版.zip`，把这一页的链接发给朋友即可。

## 6. 以后更新
网页上直接改文件也行：进入 `data/` → 点某个 json → 右上铅笔图标编辑 → Commit changes；或者再点 **Upload files** 上传新的页面图（覆盖同名文件）。改完去 Actions 再点一次 Run workflow。

---

# 手机上怎么用（GitHub Pages，免费）

仓库根目录已经放好 `index.html`，它就是网页版入口，数据就在同级 `data/` 里，所以**开一下 Pages 就有手机能访问的网址**。

## 1. 打开 Pages
仓库页 → **Settings** → 左侧 **Pages** → Source 选 **Deploy from a branch** → Branch 选 **main**、目录选 **/(root)** → **Save**。

等 1～2 分钟，页面顶部会出现网址：

```
https://你的用户名.github.io/suyi-kaoyan/
```

## 2. 手机上打开
- 手机浏览器直接输入这个网址，建议加到桌面/书签。
- 界面已按手机重排：顶部是标题、搜索和按钮，左下角「目录」按钮弹出章节树。
- 点「原页 p.X」打开扫描图，**双指缩放、单指拖动**，工具栏「＋ / － / 100%」也能调。
- 做题、划词批注都在手机上可用；记录存在手机浏览器里（换浏览器或清缓存会丢）。

## 3. 给朋友
直接把 `https://你的用户名.github.io/suyi-kaoyan/` 发微信就行，iPhone 和安卓都能开，不用装任何东西。

## 4. 注意
- 手机流量下每页原图约 0.5MB，**点开哪页才加载哪页**，不点不耗流量。
- 想更省流量，可以在 `data/页面/` 里换成 1400px 左右的压缩图（电脑端也照样清楚）。
- Pages 只对 **Public** 仓库免费开放；私有仓库需要 GitHub Pro。
- 仓库根目录的 `index.html` 和 `ui/index.html` 是同一份，改界面时记得两个都换（或者只改 `ui/` 再复制一份到根目录）。

---

# 2026-12-16 更新：第二批资料（导入包 v2）

## 这次多了什么

软件界面（`index.html`）新增 3 个能力：**导入包也能看原书整页**（点图放大、左右翻全书）、**挖空自测**（点空看答案）、音频（暂未使用）。

`data/导入/` 下现在有 5 个包（`index.json` 已列好）：

| 文件夹 | 内容 | 文件数 | 大小 |
|---|---|---|---|
| `腿姐四套卷` | 之前就有的 132 题 | 2 | 0.2MB |
| `乘风肖1000笔记` | 1143 道选择题（新） | 2 | 0.7MB |
| `乘风一本通` | 考点一本通 上133页 + 下164页 原书整页，按 部分→章→考点 分卡 | 299 | 73MB |
| `腿姐一轮带练` | 肖秀荣1000题·腿姐解析版 1071 题 + 肖1000帽子题318条挖空 + 每日任务/马原口诀/史纲速记表/二轮计划表原书整页 | 266 | 33MB |

## 怎么传上去（两种办法，选一种）

### 方法 A：GitHub Desktop（推荐，一次搞定）

1. 把这次发你的 `苏一app` 文件夹**覆盖**掉你电脑上原来那个仓库文件夹（保留 `.git` 隐藏文件夹不要删）。
2. 打开 GitHub Desktop → 左下角填一句 summary（如「第二批资料：乘风一本通+腿姐一轮带练」）→ **Commit to main** → 右上 **Push origin**。
3. 等它传完（约 106MB，看网速）。
4. 想同时更新桌面安装包：去仓库 **Actions → 打包 Windows 版 → Run workflow**。

### 方法 B：网页上传（每次最多 100 个文件，要进对目录）

规则不变：**先点进目标文件夹**（看面包屑路径对），再 **Add file → Upload files** 拖入。按下面清单一批一批来：

| 顺序 | 先进入这个目录 | 这一批传什么 | 批次 |
|---|---|---|---|
| 1 | 仓库根 | `index.html`（覆盖） | 1 |
| 2 | `data/导入/` | `index.json`（覆盖） | 1 |
| 3 | `data/导入/乘风肖1000笔记/` | `pack.json`、`题目.json` | 1 |
| 4 | `data/导入/乘风一本通/` | `pack.json`、`讲义.json` | 1 |
| 5 | `data/导入/乘风一本通/页/上/` | `001.jpg–100.jpg` | 1 |
| 6 | 同上 | `101.jpg–133.jpg` | 2 |
| 7 | `data/导入/乘风一本通/页/下/` | `001.jpg–100.jpg` | 1 |
| 8 | 同上 | `101.jpg–164.jpg` | 2 |
| 9 | `data/导入/腿姐一轮带练/` | `pack.json`、`讲义.json`、`题目.json` | 1 |
| 10 | `data/导入/腿姐一轮带练/页/口诀/` | 全部 16 张 | 1 |
| 11 | `data/导入/腿姐一轮带练/页/史纲表/` | 全部 48 张 | 1 |
| 12 | `data/导入/腿姐一轮带练/页/总表/` | 全部 2 张 | 1 |
| 13 | `data/导入/腿姐一轮带练/页/任务/` | `001.jpg–100.jpg` | 1 |
| 14 | 同上 | `101.jpg–197.jpg` | 2 |

> 选文件小技巧：在文件夹里点第一个文件，按住 **Shift** 再点第 100 个，就一次选中 100 个，直接拖进网页上传框。
> 如果网页里这些子文件夹还不存在：进到上一级目录 → **Add file → Create new file** → 文件名框里输入 `页/上/001.jpg`（带斜杠会自动建文件夹）……太麻烦，还是用 **方法 A** 吧。
> 传完手机端记得**强刷**一次（清缓存），不然还是旧界面。

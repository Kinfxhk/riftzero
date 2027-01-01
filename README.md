# RiftZero

> **《英雄聯盟》Windows x64 極地大亂鬥（ARAM 450）＆ 海克斯大亂鬥（ARAM: Mayhem 2400 / KIWI）實戰助手**
>
> 即時推算選角換人後的整隊勝率，載入時比較雙方 5v5 陣容，依版本表現推薦流派、按英雄與模式釘選個人預設、自動切換遊戲內商店分頁、81 套 Wiki 覆核冷門黑科技流派、425 組量化隊伍技能連招與時間軸、本機 WinRT OCR 海克斯選卡推演，以及針對 720p～4K 精調的零遮擋 Hextech 浮窗。

[![Latest Release](https://img.shields.io/github/v/release/Kinfxhk/riftzero?label=Release&color=c8aa6e&style=flat-square)](https://github.com/Kinfxhk/riftzero/releases)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-0ac8b9?style=flat-square)](#快速安裝指南)
[![Modes](https://img.shields.io/badge/Modes-ARAM%20450%20%7C%20Mayhem%202400-1e282d?style=flat-square)](#核心特色)
[![Stack](https://img.shields.io/badge/Stack-Tauri%202%20%C2%B7%20Rust%20%C2%B7%20React%2019-785a28?style=flat-square)](#從原始碼建置)

**RiftZero v2.9.0** 提供 Windows x64 安裝版與免安裝版。已公開版本請見 [GitHub Releases](https://github.com/Kinfxhk/riftzero/releases)。

---

## 核心特色

### 1. 三層遊戲內商店自動切換 ＆ 符文／技能同步
- **選角即同步自訂裝備**：選角或換角後自動透過 LCU 寫入專屬 `[RiftZero]` 裝備配置（安全合併，絕不覆蓋個人既有裝備集；遇 HTTP 413 自動降級備援並回讀核實）。
- **自動切換商店預設分頁**：支援自動寫入並儲存 `ItemShop.CurrentTab = 2`，開商店直接落入「自訂裝備」分頁，省去每次手動切換。
- **一鍵／自動同步符文與召喚師技能**：依當前選定流派同步對應符文頁（不刪個人頁面）與召喚師技能（支援自訂閃現鍵位 `D` / `F`）。
- **按購裝次序調整**。主流與 81 套黑科技共用規劃。按已完成裝備安排首件、第二件及後期裝，支援 14 張升級與任務卡。水滴進化前後視作同一件，已有散件只抵扣一次。
- **局內針對**。依敵方等級、戰績與裝備估算傷害比例。看到敵方海克斯後，可在對戰頁標記巨人、吸血、厚盾與雙防。浮窗會調整切坦、重傷、破盾及防裝次序。選卡後按 `Alt+1–4` 記錄，查看下一件建議。
- **版本與更新**。預設啟動時檢查 GitHub 正式版，快取 24 小時，沒有遊戲資料上傳。可在設定停用或手動檢查。主視窗可稍後提醒或略過版本，局內只在死亡、商店展開且沒有選卡時顯示一行提示。
- **購裝取捨**在桌面出裝路線下方列出最多三項建議，涵蓋穿透、爆發門檻、重創時機、順風偏誤與心之鋼模式倍率。經典疊層轉換為 5%，海克斯為 10%。
- **模式修正**依目標體型評估巨人殺手。海克斯的犽宿、犽凝可在殞落王者之劍後買殞落之祭，雙倍暴擊計入 50%。艾希 W 已不觸發帝王命令。海克斯排除虛弱，兩種模式均排除梅賈的竊魂卷。

### 2. 81 套 Wiki 覆核冷門／黑科技流派（71 位英雄 · 7 大分類）
- **雙模式全面支援（ARAM 450 + 海克斯大亂鬥 2400）**：於 **「英雄榜 → 黑科技總覽」** 可按七種分類或本版表現篩選。只會按需載入可見英雄的資料，點選即可預覽出裝、符文與主點順序。查看本場英雄時，按 **「套用至本場」** 才會切換對戰流派。
- **涵蓋全部經典跨定位 ARAM 玩法**：

| 分類 | 代表流派舉例（全數經 DDragon `16.24` ＆ Riot Wiki 實時覆核） |
| --- | --- |
| **大招冷卻 (`ult_cdr`)** | **艾希「主R大招流」**（保留 `惡意 + 視界專注 + 公理弧刃` 混搭出裝與 `奧術彗星 + 公理奧術大師 + 終焉獵人`）、剛普朗克 AP 全圖核彈、卡爾瑟斯、夜曲、好運姐公理流 |
| **AD 轉 AP (`ad_to_ap`)** | **路西恩 AP W 消耗**、**圖奇 AP E 毒爆**（保留 `納什之牙` 首核心）、**法洛士 AP 枯萎秒坦**、好運姐 AP E 灼燒、凱莎 AP W 狙擊、寇格魔、伊澤瑞爾、婕莉穿牆雷射、納瑟斯 AP E 圈、嘉文四世 AP E 旗、雷葛爾雙 W 核彈、賈克斯、趙信、希瓦娜、薩科、烏迪爾、弗力貝爾、伊瑞莉雅、沃維克等 |
| **坦轉 AP (`tank_to_ap`)** | 墨菲特、茂凱、布里茨、阿姆姆、納帝魯斯、努努、亞歷斯塔、科加斯、札克、古拉格斯、貪啃奇、加里歐、史瓦妮、瑟雷西 |
| **心之鋼坦 (`heartsteel_tank`)** | 飛斯、阿卡莉、卡特蓮娜特效坦、黛安娜、艾克冰拳坦、維迦純坦法師、斯溫、泰達米爾、巴德、嘉文、李星 |
| **AP 轉 AD (`ap_to_ad`)** | **瑟雷西 AD 暴擊一鞭**、逆命、凱能、妮可、勒布朗、阿璃、露璐攻速皮克斯、巴德、提摩、凱爾 |
| **輔助輸出／護盾** | 卡瑪 RQ、索娜巫妖、珍娜、娜米、銳空、埃爾文、睿娜妲、**李星護盾流**、**奧莉安娜護盾流** |
| **穿甲消耗** | 凱特琳大招一槍、希維爾、吉茵珂絲 W+R 狙擊、剎雅、法洛士、克黎思妲、賽恩拆塔 |

#### 版本表現與個人預設

- **勝率優先的「自動」推薦**會排除佔比不足 8% 的流派，考慮樣本量與估算誤差，混合出裝也會參考 OP.GG 核心順序。以 16.24.6 海克斯資料為例，艾希優先選暴擊射手，墨菲特優先選護甲坦克，薩科 AP 魔盒仍獲推薦。
- **分模式估算**。2400 按核心順序或選用率取最多兩件代表裝，使用較小的樣本數，向同來源基準收縮。450 獨立比較 OP.GG 核心組合與定位資料，不計海克斯。標記反映本版樣本，無法證明官方改動或個人勝率。
- **本場手動選擇優先**，其次是你釘選的預設、已投入的裝備、關鍵海克斯、陣容及一般推薦。候選卡也使用相同規則。偏弱與未觀測仍可遊玩、同步，只有經最新裝備表確認核心失效時才會阻止同步。資料不足時會標示快照或舊版。
- **「設定 → 冷門流派與自訂預設」** 可切換穩健推薦、自由探索或嚴謹上分，也能逐項移除或清空預設。點選流派旁的 **「設為預設」**，即可為該英雄與模式保留喜愛的玩法。

| 推薦方式 | 對戰流派列 | 海克斯轉換 |
| --- | --- | --- |
| 穩健推薦（預設） | 顯示強勢、可用及已選流派，按「更多玩法」展開其餘選項 | 缺乏可靠流派時提供轉換裝備與風險提示 |
| 自由探索 | 直接展開所有流派 | 可依海克斯或陣容轉入娛樂玩法 |
| 嚴謹上分 | 收起偏弱、娛樂玩法，保留本場已選或已投入的路線 | 只自動推薦有足夠證據的流派 |

### 3. 整隊勝率、5v5 對比與 425 組技能連招
- **精確出招次序與時間差**：選角與對戰即時計算最多四步的團隊連招時間軸（以進場或命中為 `T+0.00s`，負值代表提前掛球／預埋陷阱），並以 **132/132 Riot Wiki 實時技能模板** 核對施法時間、彈道與控制秒數。
- **控場區間聯集不重複計算**：重疊控制只計聯集（例如墨菲特 R 1.50s + 奧莉安娜 R + 犽宿 R 1.00s 預留 0.15s 安全緩衝，精算為 2.35s 淨控場），並標出 **6 大反配合防雷**（如巴德 R 令爆發落空、雷娜塔 W 與極靈 R 復活衝突、貪啃奇無法吞引導中大招等）。
- **整隊預估勝率**依模式將個人勝率按樣本數向 50% 收縮，再以對數勝算合併 173 位英雄的傷害比重、12 項能力、技能連招和反配合。整隊修正是模型估計與收縮後個人平均的差距。單項影響以五五波為基準，不能直接加總。
- **候選區分析**按換後整隊勝率排序。最佳候選比原陣容高至少 1.5 個百分點才建議交換。試用「模擬選角」時，按「交換」即可比較五射手與補前排後的預估勝率。
- **載入與對戰**在確認十位英雄後顯示雙方機率、傷害比例、開戰與切坦能力和開局建議。兩方勝率合計 100%。模型推算只反映陣容，未計玩家操作、經濟或即時戰況，亦未以獨立對局樣本驗證預測準確度。

#### 永久決策與搭檔建議
- **克黎思妲與賽勒斯**可比較 25 位誓約搭檔的落點、技能次序、蓄力和引導限制。克黎思妲可在 3:00 前重綁，賽勒斯遇上敵方克黎思妲時可用 0g 購買漆黑長矛（3600）。遠程後排以保命為先，避免綁定悠咪。
- **鄂爾**在 Lv 14–17 依隊友成長性、戰績和持有裝備推薦鍛造順序。按裝備欄順序檢查 2,000g 以上、非鞋、非起手裝的傳說裝候選。資料無法確認是否已經鍛造，請跳過已升級者。
- **慨影**依雙方前排和敵方遠程人數選紅凱或藍凱。**悠咪**優先跟隨攻速或突進核心。**卡力斯**以 W 起手，依對手選 Lv 11、16 進化。[進化 W 技能模板](https://wiki.leagueoflegends.com/en-us/Template:Data_Kha%27Zix/Evolved_Spike_Racks?action=raw)列出一般緩速 40%，孤立時 60%。
- 桌面保留決策詳情。商店只在展開時顯示單行限時提示，與更新提示共用一行。提示按時間、等級和裝備推算，並不代表已偵測到實際綁定、變身或進化。程式不會代為執行。

### 4. 海克斯大亂鬥三卡／四卡本機 OCR ＆ 選後路線推演
- **拔劍吧與射程卡**。近戰化會移除颶風箭，依英雄優先安排死亡之舞、殞落王者之劍或護盾與暴擊裝。配搭射程強化改造、超狙武器或頂狙武器，近戰普攻射程分別達 275、350 或 450。選卡提示會區分強化普攻與固定技能距離。
- **純本機 WinRT OCR**：無須上傳截圖或額外模型，自動偵測或按 `F8` 辨識三選一／四選一海克斯卡（支援繁體中文、簡體中文、英文多語別名）。
- **同稀有度 P65 重骰判斷**：嚴格對比相同稀有度且未選過的卡池第 65 百分位，避免銀／金／稜鏡混算誤判；支援實戰三卡組合 `EXODIA` 標示與暴擊溢出／攻速 2.5 上限警示。
- **每張候選卡獨立推演「選後最優路線」**：每張卡即時預覽選擇後的流派轉換（青色高亮）、前三件核心裝備順序與實戰未來搭檔。

### 5. 零遮擋 ARAM 智能浮窗 ＆ 720p / 1080p / 2K / 4K / 21:9 自適應
- **小地圖物件倒數**。雙方兵營按 Live Client 事件計算 300 秒。外側補血包於 1:45、內側於 2:30 首次生成。Windows 前景遊戲的小地圖經 GDI 縮放為 256×256，在四個位置檢查綠色十字與角色遮擋。拾取後估算 92.5 秒，偵測可能受遮擋或配色影響。在對戰頁點擊補血包可開始或清除倒數。
- **小地圖設定**。預設從 `PersistedSettings.json` 或 `game.cfg` 唯讀取得位置和縮放，可改用左下、右下及 0.6–3.0 倍手動微調。浮窗只顯示倒數，關閉後停止小地圖取樣，桌面仍可手動計時。
- **ARAM 智慧雙態出裝浮窗**：
  - **存活打團中（45 秒後）**：自動收折成超薄半透明 **Hextech 微型條（佔畫面 `< 1%`）**，停靠於嚎哭深淵左上深淵空域（避開敵方目標框、斜向橋面與左下聊天室），一眼掌握下一件裝與差額。
  - **開局 45 秒內／死亡回泉／按 `Alt+B`**：自動展開三段式橫向出裝面板，無捲軸、不擋操作。
  - 支援於「設定」切換 **智慧折疊／僅購裝時／固定精簡／固定展開**、**停靠安全區（左上／右上／左中／左下／右下縫隙）**、**縮放 (`85%/100%/115%`)** 及 **不透明度 (`75%/88%/100%`)**，並附即時安全區示意圖。
- **海克斯頂冠標牌 (Crown Plate)**：嚴格定位於遊戲卡片正上方 `y = 1.2% ~ 17.4%`，底部黃銅指標對準每張卡，**0px 遮擋遊戲卡面與圖示**，預設點擊穿透。
- **全解析度與高 DPI 銳利適配**：通過 **720p、1080p、2K、4K、3440×1440** × **100%–200% DPI** 共 12 組幾何防重疊測試；主視窗啟動時亦自動依螢幕工作區縮放置中。
- **純粹 LoL Hextech 視覺**：提供深藍黃銅與淺色羊皮紙雙主題，零廣告、零彈窗干擾。

| 遊戲解析度 | 海克斯頂冠位置 & 尺寸 (物理 px) | 存活微型條 (`< 1%`) | 死亡／開局展開面板 |
| --- | --- | --- | --- |
| **720p** (`1280×720`) | `(222, 9)` · `835×115` | `184×40` | `248×178` |
| **1080p** (`1920×1080`) | `(333, 18)` · `1253×166` | `232×48` | `316×224` |
| **2K QHD** (`2560×1440`) | `(445, 24)` · `1670×222` | `309×64` | `421×299` |
| **4K UHD** (`3840×2160`) | `(667, 35)` · `2506×333` | `464×96` | `632×448` |
| **21:9 帶魚屏** (`3440×1440`) | `(885, 24)` · `1670×222`（置中） | `309×64` | `421×299` |

---

## 快速安裝指南

### 系統需求
- **作業系統**：Windows 10（2004 或以上）或 Windows 11 64 位元
- **執行環境**：[Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)（Windows 11 已內建；Windows 10 若首次開啟提示缺少請安裝「常青獨立安裝程式」）
- **遊戲視窗設定**：請在《英雄聯盟》局內設定 → 影像 → 視窗模式選用 **「無邊框視窗 (Borderless)」**（獨佔全螢幕無法顯示置頂透明浮窗及擷取畫面）

### 方式 A：安裝版（推薦）
1. 在 v2.9.0 交付檔案中找到 **`RiftZero_2.9.0_x64-setup.exe`**。
2. （建議）使用隨附的 `SHA256SUMS.txt`，於 PowerShell 核對雜湊值：
   ```powershell
   Get-FileHash .\RiftZero_2.9.0_x64-setup.exe -Algorithm SHA256
   ```
3. 執行安裝程式即可自動建立桌面與開始功能表捷徑（安裝於目前使用者目錄 `%LOCALAPPDATA%\RiftZero`，無需系統管理員權限）。

> [!NOTE]
> 目前發佈檔尚未購買商業程式碼簽署憑證。若 Windows Defender SmartScreen 顯示「Windows 已保護您的電腦」，確認檔案來自本倉庫 Releases 且 SHA-256 吻合後，點選 **「其他資訊」 → 「仍要執行」** 即可繼續安裝。

### 方式 B：可攜免安裝版（Portable ZIP）
1. 在 v2.9.0 交付檔案中找到 **`RiftZero-v2.9.0-Windows-x64.zip`**。
2. 解壓縮至任意資料夾，直接執行 `riftzero.exe`。

### 前置設定（首次使用只需做一次）
1. **安裝繁體中文 OCR 語言包（僅海克斯大亂鬥自動辨識需要）**：
   進入 RiftZero **「設定」** 查看 OCR 診斷狀態；若提示缺少 `zh-TW`，以 **系統管理員身分** 開啟 PowerShell 執行一次並重啟 RiftZero：
   ```powershell
   Add-WindowsCapability -Online -Name "Language.OCR~~~zh-TW~0.0.1.0"
   ```
2. **連接 League Client**：
   直接開啟《英雄聯盟》客戶端即會自動偵測連線；若安裝於非預設路徑，於 **「設定」** 指定含有 `lockfile` 的 `League of Legends` 資料夾即可。
3. **選擇偏好**：
   在 **「設定」** 調整閃現鍵位（`F` / `D`）、浮窗顯示模式與停靠安全區；自動接受對戰預設關閉，可依習慣開啟。
4. **免開遊戲先試玩**：
   尚未啟動遊戲也可按右上角 **「模擬預覽」** 體驗選角換角、隊伍連招時間軸、81 套黑科技流派、海克斯三／四卡選卡與浮窗折疊／展開效果（模擬模式絕不寫入遊戲）。

> [!TIP]
> 關閉主視窗預設縮至右下角系統匣繼續於背景協助同步；完整退出請在系統匣圖示按右鍵選 **「結束」**。設定與事件記錄位於 `%LOCALAPPDATA%\app.riftzero.aram\riftzero_data`。

---

## 預設快捷鍵

| 快捷鍵 | 功能 |
| --- | --- |
| `F8` | 遊戲在前景時立即掃描辨識海克斯卡片 |
| `Alt + B` | 智慧／僅購裝模式切換固定展開或恢復自動；固定模式則開關商店浮窗 |
| `Alt + H` | 喚出主視窗並切至海克斯選卡助手 |
| `Alt + I` | 暫時開啟選卡浮窗滑鼠互動（5 秒後自動恢復點擊穿透） |
| `Alt + 1` ～ `Alt + 4` | 依畫面左至右記錄已選海克斯卡（僅於選卡浮窗顯示時註冊） |
| `Alt + Esc` | 收起選卡浮窗（不攔截遊戲內 `Esc` 鍵） |

*註：快捷鍵僅用於向 RiftZero 記錄選擇或切換浮窗，不會代替玩家於遊戲內按鍵、選卡或購買裝備。*

---

## 技術架構、資料來源與安全聲明

<details>
<summary>展開檢視資料來源、合規聲明與安全機制</summary>

- **即時資料來源**：
  - [ARAMGG](https://data.dtodo.cn/api/client/v1/config?locale=zh-TW)：海克斯大亂鬥英雄統計、裝備分佈、單卡與三卡實戰樣本。
  - [OP.GG](https://lol-api-champion.op.gg/api/global/champions/aram)：隨機單中 450 出裝、符文、起手裝與技能。
  - [Data Dragon](https://ddragon.leagueoflegends.com/api/versions.json) ＆ [CommunityDragon](https://raw.communitydragon.org/latest/game/maps/modespecificdata/kiwi.bin.json)：官方裝備／符文／圖示與 KIWI 機制標籤、多語卡名。
  - [League Wiki](https://wiki.leagueoflegends.com/en-us/Module:ChampionData/data?action=raw)：ARAM 平衡修正與 200+ 技能模板數值覆核（[spells.json](src-tauri/src/combos/spells.json)、[offmeta.json](src-tauri/src/advisor/offmeta.json)）。
- **離線快照**：內附 16.24.6 本機快照（173 位英雄、244 張 KIWI 卡、16 份英雄詳情與 81 套黑科技配置），無網路或首次開啟仍可正常運作。
- **零侵入安全原則**：
  - 僅使用本機 LCU REST / WebSocket（限回環介面 並以公開 Riot 根憑證驗證 TLS）、Live Client（本機連接埠 2999） 與本機 Windows WinRT OCR 與 GDI 小地圖取樣。
  - **絕不**讀取遊戲記憶體、**絕不**注入 DLL、**絕不**模擬鍵鼠巨集、**絕不**上傳或保存任何遊戲截圖。
- **Riot Games 政策聲明**：
  - 依 [Riot 開發者政策](https://developer.riotgames.com/docs/lol#use-cases-for-production-keys)，介面不直接展示海克斯增幅裝置勝率，改以綜合契合度評分、排名與樣本量呈現。
  - RiftZero is not endorsed by Riot Games and does not reflect the views or opinions of Riot Games or anyone officially involved in producing or managing League of Legends. League of Legends and Riot Games are trademarks or registered trademarks of Riot Games, Inc. League of Legends © Riot Games, Inc.

</details>

---

## 從原始碼建置

### 本地開發與完整驗證（macOS / Windows）

```sh
pnpm install --frozen-lockfile
pnpm verify:drift     # 比對 DDragon、CDragon kiwi.bin（含未公告暗改）、Wiki 光環與勝率突變
pnpm verify:offmeta   # 實時比對 DDragon 16.24 與 81 套 Riot Wiki 黑科技係數
pnpm verify:combos    # 實時比對 132 組 Riot Wiki 技能連招模板
pnpm typecheck
pnpm test -- --run
pnpm build
(cd src-tauri && cargo fmt --check && cargo test && cargo clippy --all-targets -- -D warnings)
pnpm tauri dev
```

### 自動化官方改動與暗改監察（GitHub Actions）

本倉庫已配置 [`.github/workflows/patch-watchdog.yml`](.github/workflows/patch-watchdog.yml)，每日 `02:00 UTC`（`10:00 HKT`）及手動觸發時自動比對 [`data/patch-baseline.json`](data/patch-baseline.json)：

- **Riot Data Dragon**：偵測版本號更新、新英雄上線，以及 110 件追蹤裝備的 Map 12 可用性、價格、屬性與被動文案改動。
- **CommunityDragon 原始客戶端檔案（`kiwi.bin.json` ＆ `v1/items.json`）**：直接比對 244 張海克斯增幅裝置的原始二進位數值（`DataValues`）與客戶端裝備文案，可捕捉 **未寫入更新公告的客戶端暗改／熱修**。
- **League Wiki 實時核對**：比對 160 位英雄 ARAM 平衡光環、155 項 ARAM 專屬覆寫、81 套黑科技技能係數及 132 組隊伍連招模板。
- **勝率突變異常偵測**：監察 OP.GG（450，樣本 ≥ 5,000）與 ARAMGG（2400）勝率單日大幅波動（±2.5～3.0 pp），輔助識別純伺服器端無公告改動。
- **不洗版去重通知**：偵測到實質改動時自動建立或更新單一 `patch-drift` Issue 並列出待覆核檔案清單；修正完畢後執行 `pnpm watchdog:update` 即可刷新基線。

### 在 macOS 交叉編譯 Windows x64 安裝版與可攜版

需預先安裝 `cargo-xwin`、`llvm`、`lld`、`nsis` 與 `x86_64-pc-windows-msvc` Rust target：

```sh
export LANG=en_US.UTF-8 LC_ALL=en_US.UTF-8
export PATH="$(brew --prefix lld)/bin:$(brew --prefix llvm)/bin:$(brew --prefix rustup)/bin:$(brew --prefix)/bin:$HOME/.cargo/bin:$PATH"
RUSTFLAGS="-C target-feature=+crt-static --remap-path-prefix=$HOME=./build --remap-path-prefix=$PWD=./source" \
  XWIN_ACCEPT_LICENSE=yes pnpm tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc --bundles nsis
sh scripts/package-windows.sh
```

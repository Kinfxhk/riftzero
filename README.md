# RiftZero v2.4.0

Windows x64 單中助手，支援隨機單中 450、海克斯大亂鬥 2400 / KIWI 及自訂咆嘯深淵。使用 Tauri 2、Rust、React 19、TypeScript 和 Tailwind CSS 4。介面提供深藍黃銅和淺色羊皮紙兩種主題。

## 安裝與試用

在 `dist-windows` 選擇 NSIS 安裝程式，或解壓縮可攜版後執行 `riftzero.exe`。建議使用 Windows 10 2004 以上或 Windows 11 x64，並安裝 [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)。檔案未簽署，請先核對 SHA-256。macOS 可用原生開發版試用介面與模擬對戰，畫面辨識限 Windows。

- 按「模擬預覽」測試吉茵珂絲換角、兩種模式、三選一或四選一、即時金幣及兩個浮窗。預覽期間不會送出遊戲寫入請求。
- 開啟 League Client 後，若未自動連線，在「設定」指定含有 lockfile 的安裝資料夾。閃現預設 F，可改為 D。自動接受對戰預設關閉。
- 關閉視窗預設縮到系統匣。完整退出請按系統匣選單的「結束」。設定及記錄位於 `%LOCALAPPDATA%\app.riftzero.aram\riftzero_data`，可從「設定」匯出事件記錄。

## 局內浮窗顯示與安全區

- 智慧模式在開局 45 秒內與死亡時展開六件出裝、流派、金幣、傷害傾向及重傷提示。遊戲時間到 45 秒後，存活時改為精簡列，顯示下一件裝備與差額。選「僅購裝時」會在此時隱藏。兩種模式都可按 Alt+B 固定展開，再按一次恢復自動。另可固定精簡或固定展開。
- 在「設定」選左上、右上或左中，調整大小（85%、100%、115%）與背景不透明度（75%、88%、100%）。示意圖以預設遊戲介面為準。自訂聊天框或介面縮放可能改變可用位置。
- 選卡推薦放在遊戲卡框上方，黃銅箭頭對應各選項。預設點擊穿透，按 Alt+I 暫時顯示記錄按鈕。浮窗依遊戲視窗尺寸與顯示器 DPI 調整。模擬預覽的「局內選卡」使用智慧模式，按「模擬死亡展開」或「模擬存活精簡」即可切換，亦可開啟原生浮窗。
- 版面測試涵蓋 720p、1080p、2K、4K 與 3440×1440 共 12 組解析度及 DPI。主視窗啟動時依可用工作區與系統邊框調整大小及置中。

## 隊伍連招與候選區

- 選角和對戰會依隊伍成員計算最多四步的連招。以時間軸標示的命中或進場事件為零點，負值代表提前準備。模擬選角從吉茵珂絲接陷阱開始，換成犽宿可看奧莉安娜掛球、墨菲特進場及接大。卡莎碧雅可接提摩的毒，凱特琳可在巴德凝滯期間預埋陷阱。
- 連控增益以同時命中的最長控制為基準。擊飛接大預留 0.15 秒，預置陷阱預留 0.05 秒。墨菲特命中後 1.35 秒接犽宿 R，預估共 2.35 秒，比同時施放多 0.85 秒。奧莉安娜 R 的暈眩若完全重疊，無法額外延長。區域覆蓋只比較控場時間和輸出時間，敵人仍可能位移。假設、技能等級、韌性、飛行距離及網路延遲會影響結果。
- 每位候選者與相同隊友重算。以 50 分起算，加入模式勝率偏差 × 160、階級差 × 3、單中傷害倍率差 × 15 及陣容補缺。取該英雄解鎖的前四組聯動，按權重與可靠性乘積遞減計入 100%、55%、25%、10%，上限 22 分。全隊衝突最多扣 10 分，總分限 0–100。高出目前英雄至少 3 分才建議交換。展開列可查看明細，程式不會自動交換。
- [技能表](src-tauri/src/combos/spells.json)列出 League Wiki 原始模板、數值及條件。執行 `pnpm verify:combos` 會即時比對，連線失敗或資料變更都會以非零狀態結束。評分權重、可靠性和輸入容錯屬規劃估計。計算不讀取角色位置，示例採用球距 370、一般飛行距離 600、突進時間 1.25 秒。地形擊飛的 0.25 秒為反應目標。
- [煞蜜拉被動](https://wiki.leagueoflegends.com/en-us/Template:Data_Samira/Daredevil_Impulse?action=raw)可對定身目標強化普攻，對英雄續擊飛須先有擊飛。魔甘娜 Q 後須先接犽宿 Q3。[奧莉安娜被動](https://wiki.leagueoflegends.com/en-us/Template:Data_Orianna/Clockwork_Windup?action=raw)估算隊友牽引距離約 1355，建議在 1225 內按 R。[黛安娜 R](https://wiki.leagueoflegends.com/en-us/Template:Data_Diana/Moonfall?action=raw)的 1 秒是引爆延遲，拉動最長約 0.5 秒。

## 流派與選卡

- 兩種模式都能在「英雄榜 → 黑科技總覽」按七個分類瀏覽 71 位英雄的 81 套出裝。點選一列就會鎖定該流派。艾希「主R大招流」保留惡意、帝王命令、視界專注和公理弧刃。路西恩「AP W消耗流」改為主 W、副 E、最後 Q。選角時按「套用符文」或「立即同步至遊戲商店」即可分別寫入當前流派的符文或裝備與技能主點提示。
- 九種流派每位英雄最多顯示五種。海克斯大亂鬥按每組前三件裝備的選用率合計排序，次要流派須有至少兩件不同裝備且達首位權重的 4%。普通單中按該模式的核心與延伸裝備順序估算。單件裝備分布無法代表實際同時購買的組合。純手選配置不會製造勝率或擠掉預設主流。
- 「自動」依序考慮關鍵海克斯、已購裝備、其他已選卡、隊伍缺口及主流出裝。兩件代表裝備可鎖定混合流派。一般路線投入至少 2,400 G 且領先 1,200 G 視為成型，排除鞋子與不足 1,000 G 的散件。隊伍補位只考慮權重至少 12% 的流派。手動選擇優先，換英雄或新對戰後重設。
- 海克斯大亂鬥顯示最多四張核心卡。符合核心卡加 6 分，大招流遇到禁用大招的「基本功夫」扣 45 分並標記避雷。路西恩、圖奇和法洛士等英雄選取 ADAPt 後會自動切往對應的 AP 出裝。啟用自動同步時，切換本場流派會更新商店。
- [流派表](src-tauri/src/advisor/offmeta.json)記錄每套配置、技能說明及 Wiki 來源。執行 `pnpm verify:offmeta` 會即時比對 DDragon 16.24 咆嘯深淵裝備、起手預算、符文路徑、英雄、快照卡名與 League Wiki 技能模板。技能數值來自模板，裝備順序與海克斯推薦屬編輯選擇。
- 每張候選卡獨立模擬選取後的路線。青色代表轉換流派，物品依購買順序排列，未來搭檔來自實戰三卡組合。手動鎖定後，只有物攻與魔攻轉換卡會預覽另一條路線。重骰比較採用相同稀有度且尚未選過的卡池第 65 百分位。

## 商店與對戰

1. **選角同步**。換角後等候 250 毫秒，再依序讀取、合併、寫入和回讀。只管理標題以 `[RiftZero]` 或 uid 以 `riftzero-` 開頭的配置。讀取失敗或缺少有效陣列時中止。HTTP 413 會改送單一配置。同步後會核對英雄、地圖、各區裝備及原有個人配置。符文只重用可編輯的專屬頁或新增一頁，容量不足時保留全部現有頁面。
2. **預設分頁**。同步成功後，若客戶端公開 `ItemShop.CurrentTab`，會嘗試將它設為 2、儲存，再讀取確認。此設定會保留。關閉自動切換會停止後續修改。若狀態顯示不支援，請手動點選「自訂裝備」。
3. **局內出裝**。遊戲通常只在載入時讀取配置。Live Client 每約 1.5 秒更新金幣與裝備。記錄已選卡後，浮窗會重算裝備路線，變更亦可供重連時使用。合成費、傷害傾向及上限提示是估算，請以遊戲數值為準。

| 按鍵 | 用途 |
| --- | --- |
| F8 | 在遊戲前景立即辨識 |
| Alt+B | 固定展開或恢復自動，固定模式則開關浮窗 |
| Alt+H | 開啟選卡助手 |
| Alt+I | 暫時開啟互動，5 秒後恢復穿透 |
| Alt+1～4 | 依畫面位置記錄選擇，只在選卡浮窗開啟時註冊 |
| Alt+Esc | 收起選卡浮窗（不攔截遊戲內 Esc） |

請使用無邊框視窗。WinRT OCR 在本機處理遊戲螢幕中央區域，不會上傳或保存截圖。辨識結果可手動修正。若缺少繁體中文 OCR，在系統管理員 PowerShell 執行以下指令，再重新啟動程式。

```powershell
Add-WindowsCapability -Online -Name "Language.OCR~~~zh-TW~0.0.1.0"
```

## 資料與限制

- [ARAMGG](https://data.dtodo.cn/api/client/v1/config?locale=zh-TW) 提供海克斯英雄統計、裝備、單卡與三卡樣本。[OP.GG](https://lol-api-champion.op.gg/api/global/champions/aram) 提供普通單中資料、符文、起手裝及缺少時的鞋子與技能。標示 450 的資料來自普通單中。單件裝備樣本會標為首件。
- [Data Dragon](https://ddragon.leagueoflegends.com/api/versions.json) 提供圖示及靜態資料。[CommunityDragon](https://raw.communitydragon.org/latest/game/maps/modespecificdata/kiwi.bin.json) 提供 KIWI 標籤、數值和多語卡名。[League Wiki](https://wiki.leagueoflegends.com/en-us/Module:ChampionData/data?action=raw) 提供單中平衡資料。靜態數值會受版本變動影響。
- 首次離線可使用 16.24.6 快照，涵蓋 173 位英雄、244 張 KIWI 卡、16 位英雄詳情與黑科技總覽圖示。當中 234 張卡有 ARAMGG 全局階級，其餘僅有機制資料。其餘英雄詳情按需下載。程式會驗證 JSON 並以暫存檔原子替換。缺少圖示時顯示名稱縮寫。更新失敗時可能使用舊資料。
- 海克斯契合度是 0–100 的比較分數，綜合樣本收縮、排名、英雄類型、機制與屬性上限。EXODIA 需要符合實戰三卡組合。辨識不足三張不顯示重骰判斷。依 [Riot 開發者政策](https://developer.riotgames.com/docs/lol#use-cases-for-production-keys)，介面不顯示增幅裝置或其組合勝率。玩家自行決定選擇與購買。
- 本工具僅以本機 LCU REST / WebSocket、Live Client 及畫面辨識取得遊戲狀態。未讀取遊戲記憶體、注入 DLL、模擬鍵鼠或使用私人 API 金鑰。LCU 不受官方支援，端點、權限及回傳格式可能變動。公開發行前須依 [Riot 開發者入口](https://developer.riotgames.com/docs/lol#league-client-api) 登記使用方式並確認政策。未取得 Riot 認證。
- 本機服務固定使用 127.0.0.1，驗證 Riot 憑證鏈及握手簽章，以內附的 Riot CA 取代一般網域名稱比對。公開根憑證取自 [league-connect 6.0.0-rc13](https://www.npmjs.com/package/league-connect/v/6.0.0-rc13)。
- Riot 遊戲、角色及圖像權利屬 Riot Games。RiftZero is not endorsed by Riot Games and does not reflect the views or opinions of Riot Games or anyone officially involved in producing or managing League of Legends. League of Legends and Riot Games are trademarks or registered trademarks of Riot Games, Inc. League of Legends © Riot Games, Inc.

## 開發與驗證

```sh
pnpm install --frozen-lockfile
pnpm verify:offmeta
pnpm verify:combos
pnpm typecheck
pnpm test -- --run
pnpm build
(cd src-tauri && cargo fmt --check && cargo test && cargo clippy --all-targets -- -D warnings)
pnpm tauri dev
```

在已安裝 cargo-xwin、LLVM、LLD、NSIS 和 MSVC Rust 目標的 macOS 上建立 Windows 版，或建立本機測試版。

```sh
export LANG=en_US.UTF-8 LC_ALL=en_US.UTF-8
export PATH="$(brew --prefix lld)/bin:$(brew --prefix llvm)/bin:$(brew --prefix rustup)/bin:$(brew --prefix)/bin:$HOME/.cargo/bin:$PATH"
RUSTFLAGS="-C target-feature=+crt-static --remap-path-prefix=$HOME=./build --remap-path-prefix=$PWD=./source" XWIN_ACCEPT_LICENSE=yes pnpm tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc
sh scripts/package-windows.sh
pnpm tauri build --debug --bundles app
```

`pnpm icons` 會從 SVG 重建圖示。圖示快取由 `node scripts/demo-assets.mjs` 重建。LCU 寫入測試使用模擬回應，OCR 測試使用字框座標。Windows 實機仍需檢查安裝、真實選角、分頁切換、多螢幕、縮放、語言包及點擊穿透。

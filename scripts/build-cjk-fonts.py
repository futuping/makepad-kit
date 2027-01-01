"""Build deterministic 3-tier disjoint Google Noto Sans SC static TTF slices for Makepad Kit.

Run inside the repository's font shell:
    nix develop .#fonts --no-update-lock-file --command python3 scripts/build-cjk-fonts.py
    nix develop .#fonts --no-update-lock-file --command python3 scripts/build-cjk-fonts.py --check

Source: locked `NOTO_SANS_SC_SOURCE` (`NotoSansSC[wght].ttf`, SIL Open Font License 1.1)
from `google/fonts` commit `87a44ad3d4535f7b3a5a715a08e8944f144afd06`.

Outputs under `crates/kit/resources/fonts/`:
  1. `NotoSansSC-Tier0.ttf` — Top ~1,850 high-frequency Simplified & Traditional Chinese
     characters across all Pinyin initials A..Z + full CJK punctuation (~280 KiB gzipped),
     prefetched concurrently with Wasm startup for instant zero-tofu (`☒`) input.
  2. `NotoSansSC-Core.ttf`  — Disjoint remainder of GB2312 L1+L2 (6,763 Simplified), Big5 L1
     (5,401 Common Traditional), Hiragana, Katakana, and Bopomofo (~1.5 MiB gzipped).
  3. `NotoSansSC-Ext.ttf`   — Disjoint remainder of all non-ASCII glyphs in `NotoSansSC[wght].ttf`
     (completing 100% of all 30,795 glyphs in uniform sans-serif UI typography).
"""

import argparse
from hashlib import sha256
from io import BytesIO
import os
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

FONT_DIR = Path(__file__).resolve().parents[1] / "crates/kit/resources/fonts"
SOURCE_SHA256 = "a3041811a78c361b1de50f953c805e0244951c21c5bd412f7232ef0d899af0da"

# High-frequency modern Simplified & Traditional Chinese corpus across all Pinyin initials A..Z
# (~95%+ cumulative character frequency in modern UI & conversational Chinese input).
TIER0_HIGH_FREQ_CHARS = (
    "的一是在不了有和人这中大为上个国我以要他时来用们生到作地于出就分对成会可主发年动同工也能下过子说产种面而方后多定行学法所民得经"
    "十三之进着等部度家电力里如水化高自二理起小物现实加量都两体制机当使点从业本去把性好应开它合还因由其些然前外天政四日那社义事平形"
    "相全表间样与关各重新线内数正心反你明看原又么利比或但质气第向道命此变条只没结解问意建月公无系军很情者最立代想已通并提直题党程展"
    "五果料象员革位入常文总次品式活设及管特件长求老头基资边流路级少图山统接知较将组见计别她手角期根论运农指几九区强放决西被干做必战"
    "先回则任取据处队南给色光门即保治北造百规热领七海口东导器压志世金增争济阶油思术极交受联什认六共权收证改清己美再采转更单风切打白"
    "教速花带安场身车例真务具万每目至达走积示议声报斗完类八离华名确才科张信马节话米整空元况今集温传土许步群广石记需段研界拉林律叫且"
    "究观越织装影算低持音众书布复容儿须际商非验连断深难近矿千周委素技备半办青省列习响约支般史感劳便团往酸历市克何除消构府称太准精值"
    "号率族维划选标写存候毛亲快效斯院查江型眼王按格养易置派层片始却专状育厂京识适属圆包火住调满县局照参红细引听该铁价严首底液官随病"
    "苏失尔死讲配女黄推显谈罪神艺呢席含企望密批营项防举球英氧势告李台落木帮轮破亚师围注远字材排供河态封另施减树溶怎止案言士均武固叶"
    "鱼波视仅费紧爱左章早朝害续轻服试食充兵源判护司足某练差致板田降黑犯负击范继兴似余坚曲输修故城夫够送笔船占右财吃富春职觉汉画功巴"
    "跟虽杂飞检吸助升阳互初创抗考投坏策古径换未跑留钢曾端责站简述钱副尽帝射草冲承独令限阿宣环双请超微让控州良轴找否纪益依优顶础载倒"
    "房突坐粉敌略客袁冷胜绝析块剂测丝协诉念陈仍罗盐友洋错苦夜刑移频逐靠混母短皮终聚汽村云哪既距卫停烈央察烧迅境印洲刻括激孔搞甚室待"
    "核校散侵吧甲游久菜味旧模湖货损预阻毫普稳乙妈植息扩银语挥酒守拿序纸医缺雨吗针刘啊急唱误训愿审附获茶鲜粮脱博善贵顺福欢希穿欢块静"
    "爸哥姐弟妹叔阿姨爷奶朋友老师同学老板客户同事邻居孩子男女父母夫妻儿女宝贝身体头脸眼睛鼻子嘴耳朵手脚腿肚子背心肝肺胃血骨肉病痛药院"
    "吃喝玩乐睡醒走跑跳坐站躺穿戴洗刷买买卖付钱块元角分贵便宜免费打折现金卡微信支付宝银行账户余额转账消费收入工资奖金税发票订单快递邮"
    "寄收发退换货店超市商场餐厅饭馆酒店宾馆医院学校公司工厂政府银行机场车站地铁公交出租车自行车飞机火车高铁船路街桥门窗房间客厅卧室厨"
    "房卫生间厕所楼层电梯楼梯桌椅床柜灯电视电脑手机平板相机手表眼镜书本笔纸包袋衣服裤鞋帽袜伞钥匙杯碗盘筷勺刀叉锅壶水茶咖啡酒牛奶果汁"
    "米饭面条面包包子饺子鸡蛋肉鱼虾鸡鸭牛羊猪菜果糖盐油酱醋辣甜酸苦咸香臭冷热温凉干湿干净脏乱整齐漂亮帅美丑胖瘦高矮长短大小多少快慢早"
    "晚今明昨前后左右上下里外中间旁边附近远近东西南北春秋冬夏年月日星期礼拜小时分钟秒钟早上上午中午下午晚上半夜晴阴雨雪风雾雷电云星太"
    "阳月亮地球世界国家城市农村乡镇街道社区公园广场山河湖海岛森林花草树叶根果种子鸟猫狗马牛羊猪鸡鸭鱼虫虎狮象兔鼠龙蛇猴猪熊鹿狼狐狸鹤"
    "红橙黄绿青蓝紫黑白灰金银粉棕暗亮透明深浅粗细厚薄宽窄轻重软硬滑糙松紧干湿新旧好坏对错真假是非善恶美丑贫富贵贱难易忙闲快慢早晚高低"
    "哈哈嘿嘿呵呵嘻嘻呜呜哇哦嗯唉呀啦嘛呗呢吧啊哟喂嗨你好您好谢谢多谢不客气对不起抱歉没关系再见拜拜请问麻烦劳驾欢迎恭喜祝贺加油努力坚"
    "测试输入搜索查找过滤排序密码账号账户用户姓名昵称邮箱手机电话地址备注描述标题内容正文摘要说明详情确认确定取消关闭返回下一步上一步完"
    "成删除移除清空编辑修改保存提交发送重置恢复撤销重做登录登入退出注销注册创建新建添加插入复制粘贴剪切全选选择选中取消选中打开展开收起"
    "折叠显示隐藏刷新加载下载上传导入导出分享链接预览打印设置配置选项参数属性状态启用禁用开启关闭只读必填可选默认自定义成功失败错误异常警"
    "告提示通知消息日志记录历史版本更新升级安装卸载部署发布构建编译运行调试停止暂停继续开始结束组件控件按钮开关复选单选下拉列表表格树图"
    "卡片弹窗对话框抽屉菜单导航标签页分页滚动条进度条加载中骨架屏徽章头像图标提示框气泡代码块编辑器画布节点连线工作台面板侧边栏顶栏底栏"
    "项目工程仓库分支提交合并冲突文件目录路径名称类型大小时间日期格式编码语言字体字号颜色背景边框圆角阴影间距宽度高度对齐居中左对齐右对"
    # High-frequency Traditional Chinese characters across daily HK/TW/MO input
    "這們個來時會過對開說還進種經動實發見點體機當現應關長問間無與樣義線認變條結意軍情總設資統較將組計別角根論運農指強決被戰則處隊給"
    "門保造規熱領海東導壓爭濟階術極交受聯權收證改轉單風打教速帶場車務萬達積議聲報鬥類離華確張馬節話整況溫傳許廣記際商驗連斷難礦週備"
    "辦響約團歷構稱準價嚴隨蘇爾講黃顯談藝席營項舉勢臺幫輪師圍遠材態施減樹僅費緊愛續輕試護練致降範繼興餘堅輸修夠筆佔財富職覺漢畫雖雜"
    "飛檢陽創壞換跑鋼責簡錢盡衝獨限環雙請讓軸紀優礎載敗敵勝絕塊劑測絲協訴陳羅鹽錯頻靠終雲衛燒境洲激審獲鮮糧脫博善歡迎測試輸入搜尋密"
    "碼帳號用戶郵箱電話備註標題內容說明確認取消刪除編輯儲存提交重置登錄註冊成功失敗錯誤警告提示載入重新整理複製貼上選擇全部設定元件按鈕"
    "清單表格對話方塊選單分頁專案團隊系統資料檔案圖片影片音訊連結程式碼字型顏色主題亮暗寬高邊距圓角陰影動畫狀態啟用停用唯讀必填預設自訂"
    "臺灣香港澳門繁體簡體網路軟體硬體伺服器資料庫瀏覽器視窗鍵盤滑鼠螢幕觸控複製貼上剪下復原重做搜尋取代檢視工具說明關於離開謝謝請問沒問"
)


def build_codepoint_tiers(full_cmap: set[int]) -> tuple[set[int], set[int], set[int]]:
    # Full CJK punctuation, smart quotes/dashes/ellipsis, enclosed symbols, and fullwidth forms.
    punct = (
        set(range(0x2010, 0x2040))
        | set(range(0x3000, 0x3040))
        | set(range(0xFE30, 0xFE70))
        | set(range(0xFF01, 0xFF66))
        | {0x00B7, 0x00D7, 0x00F7, 0xFFE0, 0xFFE1, 0xFFE5}
    )

    gb_all: set[int] = set()
    for zone in [1, 2, 3, *range(16, 88)]:
        for pos in range(1, 95):
            try:
                gb_all.add(ord(bytes([0xA0 + zone, 0xA0 + pos]).decode("gb2312")))
            except UnicodeDecodeError:
                pass

    big5_l1: set[int] = set()
    for hi in range(0xA4, 0xC7):
        for lo in [*range(0x40, 0x7F), *range(0xA1, 0xFF)]:
            if hi == 0xC6 and lo > 0x7E:
                continue
            try:
                big5_l1.add(ord(bytes([hi, lo]).decode("big5")))
            except UnicodeDecodeError:
                pass

    kana_bopomofo = set(range(0x3040, 0x3130)) | set(range(0x31F0, 0x3200))

    # Exclude ASCII (`0x00..0x7F`) because `Geist` / `LiberationMono` (Member 0) always renders ASCII.
    non_ascii_cmap = {cp for cp in full_cmap if cp >= 0x80}

    tier0 = ({ord(ch) for ch in TIER0_HIGH_FREQ_CHARS} | punct) & non_ascii_cmap
    core = ((gb_all | big5_l1 | kana_bopomofo) & non_ascii_cmap) - tier0
    ext = non_ascii_cmap - tier0 - core
    assert not (tier0 & core)
    assert not (tier0 & ext)
    assert not (core & ext)
    assert (tier0 | core | ext) == non_ascii_cmap
    return tier0, core, ext


def normalize_geist_aligned_vertical_metrics(font: TTFont, suffix: str) -> None:
    """Align vertical line-box metrics (`1005 / -295` @ `1000 upem`) 1:1 with `Geist`."""
    assert font["head"].unitsPerEm == 1000
    font["hhea"].ascent = 1005
    font["hhea"].descent = -295
    font["hhea"].lineGap = 0
    os2 = font["OS/2"]
    os2.sTypoAscender = 1005
    os2.sTypoDescender = -295
    os2.sTypoLineGap = 0
    os2.usWinAscent = 1005
    os2.usWinDescent = 295
    if hasattr(os2, "sCapHeight"):
        os2.sCapHeight = 710
    for item in font["name"].names:
        if item.nameID in (1, 3, 4, 6, 16, 21, 25):
            text = item.toUnicode().replace("Noto Sans SC Thin", f"Noto Sans SC {suffix}").replace(
                "NotoSansSC-Thin", f"NotoSansSC-{suffix}"
            )
            if f"Noto Sans SC {suffix}" not in text and "Noto Sans SC" in text:
                text = text.replace("Noto Sans SC", f"Noto Sans SC {suffix}")
            item.string = text.encode(item.getEncoding())


def build_subset(base_bytes: bytes, unicodes: set[int], suffix: str) -> bytes:
    font = TTFont(BytesIO(base_bytes), recalcTimestamp=False)
    options = subset.Options()
    options.layout_features = []
    options.name_IDs = [0, 1, 2, 3, 4, 5, 6, 13, 14]
    options.glyph_names = False
    options.recalc_timestamp = False
    options.drop_tables += ["vhea", "vmtx", "BASE", "DSIG", "GPOS", "GSUB", "GDEF"]
    subsetter = subset.Subsetter(options=options)
    subsetter.populate(unicodes=unicodes)
    subsetter.subset(font)
    normalize_geist_aligned_vertical_metrics(font, suffix)
    out = BytesIO()
    font.save(out)
    result = out.getvalue()

    # Round-trip sanity check (note: OpenType glyphs shared by multiple Unicode
    # codepoints retain their sibling cmap entries at zero extra outline cost).
    verify = TTFont(BytesIO(result))
    assert unicodes <= set(verify.getBestCmap().keys())
    assert verify["hhea"].ascent == 1005 and verify["hhea"].descent == -295
    return result


def generate_all(source_bytes: bytes) -> dict[str, bytes]:
    digest = sha256(source_bytes).hexdigest()
    if digest != SOURCE_SHA256:
        raise ValueError(f"Unexpected NotoSansSC[wght].ttf SHA-256: {digest} != {SOURCE_SHA256}")

    var_font = TTFont(BytesIO(source_bytes), recalcTimestamp=False)
    static_font = instantiateVariableFont(var_font, {"wght": 400}, updateFontNames=True)
    base_buf = BytesIO()
    static_font.save(base_buf)
    base_bytes = base_buf.getvalue()

    full_cmap = set(static_font.getBestCmap().keys())
    tier0_cps, core_cps, ext_cps = build_codepoint_tiers(full_cmap)

    return {
        "NotoSansSC-Tier0.ttf": build_subset(base_bytes, tier0_cps, "Tier0"),
        "NotoSansSC-Core.ttf": build_subset(base_bytes, core_cps, "Core"),
        "NotoSansSC-Ext.ttf": build_subset(base_bytes, ext_cps, "Ext"),
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Verify checked-in NotoSansSC TTFs match")
    parser.add_argument("--source", type=Path, default=None, help="Override NOTO_SANS_SC_SOURCE path")
    args = parser.parse_args()

    src_path = args.source or Path(os.environ["NOTO_SANS_SC_SOURCE"])
    outputs = generate_all(src_path.read_bytes())
    for filename, data in outputs.items():
        target = FONT_DIR / filename
        digest = sha256(data).hexdigest()
        print(f"{filename}: {len(data):,} bytes  sha256={digest}")
        if args.check:
            if not target.is_file() or target.read_bytes() != data:
                raise SystemExit(f"Mismatch in {target}; rebuild with scripts/build-cjk-fonts.py")
        else:
            target.write_bytes(data)


if __name__ == "__main__":
    main()

"""报告需要的事实数据：代码统计、Git 时间线、阶段与模块工时。"""

from __future__ import annotations

import datetime as dt
import subprocess
from dataclasses import dataclass
from pathlib import Path

from ..count_code import collect_stats

ROOT = Path(__file__).resolve().parents[3]
DOCS = ROOT / "docs"

PROJECT_TITLE = "小型图形绘制程序"
AUTHOR = "刘航宇"
CLASS_NAME = "机器感知与机器视觉2401"
STUDENT_ID = "312409090120"
TEACHER = "谷  亚  楠"
CATEGORY = "VI类"

# Git 提交间隔超过该小时数视为开发中断；单提交段按 1 小时计入。
SESSION_GAP_HOURS = 3.0
SINGLE_COMMIT_HOURS = 1.0

# AI 辅助工具已确认：oh my pi 智能体 + DeepSeek-V4.1 flash。
AI_DECLARATION_READY = True


@dataclass(frozen=True)
class Commit:
    sha: str
    time: dt.datetime
    subject: str
    files: tuple[str, ...] = ()


@dataclass(frozen=True)
class Session:
    start: dt.datetime
    end: dt.datetime
    commits: tuple[Commit, ...]

    @property
    def hours(self) -> float:
        if len(self.commits) == 1:
            return SINGLE_COMMIT_HOURS
        return (self.end - self.start).total_seconds() / 3600.0

    @property
    def date(self) -> dt.date:
        return self.start.date()


def _read_commits() -> list[Commit]:
    output = subprocess.check_output(
        [
            "git",
            "-c",
            "core.quotepath=false",
            "log",
            "--reverse",
            "--date=iso-strict-local",
            "--format=@@%H%x09%aI%x09%s",
            "--name-only",
        ],
        cwd=ROOT,
        text=True,
        encoding="utf-8",
    )
    entries: list[tuple[str, dt.datetime, str, list[str]]] = []
    current: tuple[str, dt.datetime, str, list[str]] | None = None
    for line in output.splitlines():
        if line.startswith("@@"):
            sha, timestamp, subject = line[2:].split("\t", 2)
            current = (sha, dt.datetime.fromisoformat(timestamp), subject, [])
            entries.append(current)
        elif line.strip() and current is not None:
            current[3].append(line.strip())
    return [
        Commit(
            sha=sha,
            time=timestamp,
            subject=subject,
            files=tuple(files),
        )
        for sha, timestamp, subject, files in entries
    ]


# 文档/报告类提交前缀；只有不修改源码、资产和构建配置时才从工时中排除。
DOCUMENT_COMMIT_PREFIXES = ("docs:", "docs(", "fix(report):", "chore(docs):")
CODE_OR_ASSET_PREFIXES = (
    "src/",
    "assets/",
    "graphics-lab/src/",
    "graphics-lab/assets/",
    "Cargo.",
    "graphics-lab/Cargo.",
    ".github/",
)


def _is_documentation_commit(commit: Commit) -> bool:
    if not commit.subject.startswith(DOCUMENT_COMMIT_PREFIXES):
        return False
    if any(path.startswith(CODE_OR_ASSET_PREFIXES) for path in commit.files):
        return False
    return True


def _group_sessions(commits: list[Commit]) -> list[Session]:
    if not commits:
        return []
    groups: list[list[Commit]] = [[commits[0]]]
    for previous, current in zip(commits, commits[1:]):
        gap = (current.time - previous.time).total_seconds() / 3600.0
        if gap > SESSION_GAP_HOURS:
            groups.append([current])
        else:
            groups[-1].append(current)
    return [
        Session(start=group[0].time, end=group[-1].time, commits=tuple(group))
        for group in groups
    ]


def _format_hours(value: float, digits: int = 1) -> str:
    return f"{value:.{digits}f}"


def _session_group(sessions: list[Session], start: dt.date, end: dt.date) -> float:
    return sum(session.hours for session in sessions if start <= session.date <= end)


def _session_hours_for_commit(sessions: list[Session], prefix: str) -> float:
    """返回包含指定提交的开发段时长。"""
    for session in sessions:
        if any(commit.sha.startswith(prefix) for commit in session.commits):
            return session.hours
    raise ValueError(f"找不到包含提交 {prefix} 的开发段")


def build_facts() -> dict:
    all_commits = _read_commits()
    commits = [commit for commit in all_commits if not _is_documentation_commit(commit)]
    sessions = _group_sessions(commits)
    total_hours = sum(session.hours for session in sessions)
    first_date = sessions[0].date if sessions else dt.date.today()
    end_date = sessions[-1].end.date() if sessions else dt.date.today()
    code_stats = collect_stats(ROOT)

    pre_hours = _session_group(sessions, first_date, dt.date(2026, 11, 29))
    dec06 = _session_group(sessions, dt.date(2026, 12, 6), dt.date(2026, 12, 6))
    dec07_08 = _session_group(sessions, dt.date(2026, 12, 7), dt.date(2026, 12, 8))
    dec08 = _session_group(sessions, dt.date(2026, 12, 8), dt.date(2026, 12, 8))
    dec14_15 = _session_group(sessions, dt.date(2026, 12, 14), dt.date(2026, 12, 15))
    dec19 = _session_group(sessions, dt.date(2026, 12, 19), dt.date(2026, 12, 19))
    dec23 = _session_group(sessions, dt.date(2026, 12, 23), dt.date(2026, 12, 23))

    stage_rows = [
        {
            "period": "2026-11-25—11-29",
            "task": "前期选题探索（未纳入最终程序）",
            "work": (
                "先以旧黑洞渲染器骨架尝试自选题，完成初步几何渲染、文档与配置探索；"
                "11-29通过QQ向教师发送黑洞演示视频和选题申请，教师反馈"
                "“有点简单，再加点东西或换个复杂点的”以及“说明写详细一点”。"
                "该阶段只保留于提交历史和本工时记录，不进入最终程序。"
            ),
            "evidence": "Git 初始化至 11-29 开发提交、QQ聊天记录（2026-11-29）、5.3 开发日志",
            "hours": pre_hours,
            "hours_text": _format_hours(pre_hours, 1),
        },
        {
            "period": "2026-12-06",
            "task": "回归默认题目与基础功能实现",
            "work": (
                "通过QQ向教师说明自选实现较复杂、效果不理想，回归“小型图形绘制程序”，"
                "教师回复“好的”。随后建立 Rust 自编 CPU 图形程序：基本图元、"
                "二维/三维变换、两种直线裁剪、三维管线、模型读取、光照、纹理、光线跟踪"
                "与阴影；接入 Blender 模型与 PBR 贴图，完成七页界面。"
            ),
            "evidence": "QQ聊天记录（2026-12-06）、图2-1—图2-7、代码1—代码8、v0.1.0（4d107ce）",
            "hours": dec06,
            "hours_text": _format_hours(dec06, 1),
        },
        {
            "period": "2026-12-07—12-08",
            "task": "边界缺陷修复与源码注释",
            "work": (
                "修复保存时序、OBJ 缺失法线 UV 接缝和裁剪后 Flat 着色 UV 采样，"
                "补充源码教学注释与回归测试。"
            ),
            "evidence": "提交 6e9a794、cb4d310、表4-1、代码5、代码6",
            "hours": dec07_08,
            "hours_text": _format_hours(dec07_08, 1),
        },
        {
            "period": "2026-12-14—12-15",
            "task": "Tauri + Vue 迁移与交互完善",
            "work": (
                "把原生位图窗口迁移为 Tauri 2 + Vue 3；拆分 graphics-lab-core，接入 "
                "CoreSession、RGBA 帧 Channel、Vue dialog调用与Rust侧保存写盘、七页面板与键盘快捷键，"
                "补充前端测试并清理旧界面。"
            ),
            "evidence": "图1-1、图2-1—图2-7、代码9、提交 60e402c",
            "hours": dec14_15,
            "hours_text": _format_hours(dec14_15, 1),
        },
        {
            "period": "2026-12-19",
            "task": "交互优化、CI 与发布验证",
            "work": (
                "补齐投影/模型交互与前端测试，接入 GitHub Actions CI 和 Windows release "
                "工作流，生成 Tauri 可执行文件与 NSIS 安装包，发布 v0.2.0。"
            ),
            "evidence": "提交 dbd31a8、09983e4、v0.2.0",
            "hours": dec19,
            "hours_text": _format_hours(dec19, 1),
        },
        {
            "period": "2026-12-23",
            "task": "算法注释、第8页真实感、光追扩展与v0.3.0发布",
            "work": (
                "先补充核心算法实现思路注释；新增第8页图形真实感串联：引入 Poly Haven CC0 "
                "花瓶模型并预处理 OBJ/线框笼/PBR 贴图，用同一模型与相机展示线框、Phong、PBR "
                "纹理和地面投影阴影；再扩展第7页光追：Snell/Fresnel/吸收透明球、区域光软阴影、"
                "Whitted/路径追踪双模式与确定性采样，接入 SetRay/Snapshot/面板和测试；随后通过"
                "PR #1合并到main，升级并发布v0.3.0，添加GPL-3.0-or-later许可证与元数据声明。"
            ),
            "evidence": "提交5c049e2、16d4018、fdd4efe、553451c、c8f58ff、PR #1、v0.3.0、图2-7—图2-8、8-overview.png、overview golden、代码8、LICENSE、便携版ZIP",
            "hours": dec23,
            "hours_text": _format_hours(dec23, 1),
        },
    ]

    # 阶段显示值之和用于封面、5.1 合计与第六章引用，统一显示口径。
    stage_sum = sum(round(row["hours"], 1) for row in stage_rows)
    total_hours_text = _format_hours(stage_sum, 1)

    module_rows = [
        {
            "name": "前期选题预研（旧黑洞渲染器，后调整题目）",
            "work": "预研选题可行性并形成阶段记录；未并入最终程序。",
            "files": "前期提交历史（未保留于当前 src）",
            "hours": _format_hours(pre_hours, 2),
            "evidence": "5.1、5.3",
        },
        {
            "name": "核心图形算法与渲染管线",
            "work": (
                "实现基本图元、二维/三维变换、编码裁剪、齐次裁剪、光栅化、消隐、"
                "OBJ 解析、光照、纹理和光线跟踪；用 Blender 生成模型与贴图。"
            ),
            "files": "src/src-core/src/{geometry,render,model,scene,core}；assets/blender/",
            "hours": _format_hours(dec06 + dec08, 2),
            "evidence": "图2-1—图2-7、代码1—代码8",
        },
        {
            "name": "Tauri 桌面外壳与 Vue 界面",
            "work": (
                "实现 Tauri 命令与 RGBA 帧通道、保存 PNG、Vue 八页面板、状态 store、"
                "快捷键和真实界面截图。"
            ),
            "files": "src/src-tauri/src/lib.rs；src/ui/src/**",
            "hours": _format_hours(dec14_15, 2),
            "evidence": "图1-1、图2-1—图2-8、代码9",
        },
        {
            "name": "第8页真实感、第7页光追扩展、v0.3.0发布与许可证（同日）",
            "work": (
                "扩展第7页光追：Snell 折射与 Fresnel 透明球、Beer–Lambert 吸收、区域光软阴影、"
                "Whitted/路径追踪双模式、区域光单点直接采样/余弦半球采样与确定性哈希；同时补充算法注释、"
                "引入 Poly Haven Antique Ceramic Vase 01 实现第8页同一花瓶四阶段真实感展示；"
                "合并PR #1、发布v0.3.0并添加GPL-3.0-or-later许可证。"
            ),
            "files": "render/raytrace.rs；config.rs；app.rs；core/{command,state,mod}.rs；src/ui/src/pages/RaytracePanel.vue；scene/overview.rs；assets/antique_vase*；LICENSE；Cargo.toml、package.json",
            "hours": _format_hours(dec23, 2),
            "evidence": "图2-7、图2-8、8-overview.png、代码8、SetRay/UI、PR #1、v0.3.0、提交5c049e2、16d4018、fdd4efe、553451c、c8f58ff、LICENSE、便携版ZIP",
        },
        {
            "name": "源码注释、测试与发布验证",
            "work": (
                "运行 Rust/前端测试和八页 golden 回归，配置 CI/release 并生成提交材料。"
            ),
            "files": "docs/scripts/**；docs/qa/**；.github/workflows/*.yml",
            "hours": _format_hours(
                _session_group(sessions, dt.date(2026, 12, 7), dt.date(2026, 12, 7))
                + dec19,
                2,
            ),
            "evidence": "5.1、5.3、表5-2",
        },
    ]

    problem_times = {
        "mirror": _format_hours(dec06, 1),
        "save_fix": _format_hours(dec08, 1),
        "tauri_migration": _format_hours(dec14_15, 1),
        "windows_ci": _format_hours(_session_hours_for_commit(sessions, "09983e4"), 1),
    }

    return {
        "commits": commits,
        "sessions": sessions,
        "total_hours": total_hours,
        "total_hours_text": total_hours_text,
        "stage_sum": stage_sum,
        "stage_rows": stage_rows,
        "module_rows": module_rows,
        "problem_times": problem_times,
        "first_date": first_date,
        "end_date": end_date,
        "development_period": f"{first_date.strftime('%Y年%m月%d日')}—{end_date.strftime('%Y年%m月%d日')}",
        "development_period_lines": (
            f"{first_date.strftime('%Y年%m月%d日')}—",
            f"{end_date.strftime('%Y年%m月%d日')}",
        ),
        "code_stats": code_stats,
    }


if __name__ == "__main__":
    facts = build_facts()
    print("开发周期:", facts["development_period"])
    print("累计投入:", facts["total_hours_text"], "小时; 阶段合计:", facts["stage_sum"])
    for row in facts["stage_rows"]:
        print(" ", row["period"], row["task"], row["hours_text"])
    for row in facts["module_rows"]:
        print(" module:", row["name"], row["hours"])
    print("代码统计:", facts["code_stats"]["groups"])

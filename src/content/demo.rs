//! Plain language for the three main boards. The project keys, role handles
//! and raw filenames remain stable for scripts, searches and technical logs.
mod people;

use super::{MissionSpec, PipelineStage, atlas::Scene};
use crate::sim::ReviewStage;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, clap::ValueEnum, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    #[value(alias = "zh-CN", alias = "zh-cn")]
    #[serde(alias = "zh-CN", alias = "zh-cn")]
    Zh,
}

impl Language {
    pub fn pick<'a>(self, en: &'a str, zh: &'a str) -> &'a str {
        if self == Self::Zh { zh } else { en }
    }
    pub fn toggle(self) -> Self {
        if self == Self::Zh { Self::En } else { Self::Zh }
    }
    pub fn actor(self, m: &MissionSpec, worker: usize) -> &'static str {
        let roster = if m.development().is_some() {
            "order-service"
        } else if m.local.is_some() {
            "store-video"
        } else {
            &m.id
        };
        people::team(roster).get(worker).map_or_else(
            || m.role_pool().get(worker).map_or("Agent", |r| r.title),
            |&(en, zh, _)| self.pick(en, zh),
        )
    }
    pub fn task(self, m: &MissionSpec, worker: usize) -> &str {
        if let Some(plan) = &m.local {
            return plan.task(self, worker);
        }
        if self == Self::Zh
            && let Some(&(_, _, task)) = people::team(&m.id).get(worker)
        {
            return task;
        }
        m.role_pool()
            .get(worker)
            .map_or("Task", |&r| m.task(r).short)
    }
    pub fn project(self, m: &MissionSpec) -> &str {
        if let Some(plan) = &m.local {
            return plan.title(self);
        }
        match m.id.as_str() {
            "store-video" => self.pick("Store video", "店铺短片"),
            "order-service" => self.pick("Order system", "订单系统"),
            "order-hub" => self.pick("Sales", "网店接单"),
            "stock-hold" => self.pick("Stock", "预留商品"),
            "pay-guard" => self.pick("Payments", "核对付款"),
            "pick-wave" => self.pick("Packing", "仓库打包"),
            "label-desk" => self.pick("Pickup", "快递揽件"),
            "ship-notice" => self.pick("Notices", "通知买家"),
            _ => &m.repo_name,
        }
    }
    pub fn company(self, name: &str) -> &str {
        match name {
            "My team" => self.pick("My team", "本组"),
            "Shop" => self.pick("Shop", "商店"),
            "Bank" => self.pick("Bank", "银行"),
            "Warehouse" => self.pick("Warehouse", "仓储公司"),
            "Courier" => self.pick("Courier", "快递公司"),
            _ => name,
        }
    }
    pub fn goal(self, m: &MissionSpec) -> &str {
        if let Some(plan) = &m.local {
            return plan.goal(self);
        }
        match m.id.as_str() {
            "store-video" => self.pick(
                "Show the weekend offer on two mugs",
                "拍一条周末促销短片，告诉顾客马克杯第二件半价",
            ),
            "order-service" => self.pick(
                "Fix duplicate orders when a customer clicks twice",
                "修复顾客连点两次下单按钮就会生成两笔订单的问题",
            ),
            "order-hub" => self.pick(
                "Keep one order per purchase",
                "合并重复提交，每次购买只保留一笔订单",
            ),
            "stock-hold" => self.pick(
                "Set aside the items in each order",
                "根据订单清单为买家留货，避免超卖",
            ),
            "pay-guard" => self.pick(
                "Confirm each payment once",
                "核对交易记录，每笔付款只确认一次",
            ),
            "pick-wave" => self.pick(
                "Pack only orders with stock and payment",
                "核对备货单和付款回执，只打包有货且已付款的订单",
            ),
            "label-desk" => self.pick(
                "Give each parcel a tracking number",
                "揽收包裹，为每件包裹分配一个快递单号",
            ),
            "ship-notice" => self.pick(
                "Send a tracking link to each buyer",
                "核对包裹和快递单号，给买家发送物流链接",
            ),
            _ => &m.sprint_goal,
        }
    }
    pub fn rule(self, m: &MissionSpec) -> &'static str {
        if let Some(plan) = &m.local {
            return plan.profile.rule(self);
        }
        match m.id.as_str() {
            "store-video" => self.pick("The offer is readable on a phone", "手机上能看清优惠内容"),
            "order-service" => self.pick(
                "Two clicks create just one order",
                "连续点击两次只生成一笔订单",
            ),
            "order-hub" => self.pick("No order appears twice", "每笔订单只出现一次"),
            "stock-hold" => self.pick(
                "No item is promised to two buyers",
                "同一件货不能留给两位买家",
            ),
            "pay-guard" => self.pick("Every payment has one receipt", "每笔付款只有一张回执"),
            "pick-wave" => self.pick(
                "Every box matches a paid order with stock",
                "每个包裹都能对上付款和备货记录",
            ),
            "label-desk" => self.pick("One tracking number per parcel", "每件包裹只有一个单号"),
            "ship-notice" => self.pick(
                "Each buyer gets the right tracking link",
                "每位买家都收到正确的物流链接",
            ),
            _ => m.acceptance().condition,
        }
    }
    pub fn proof(self, m: &MissionSpec) -> &'static str {
        if let Some(plan) = &m.local {
            return plan.profile.proof(self);
        }
        match m.id.as_str() {
            "store-video" => self.pick(
                "Show the last frame at phone size",
                "在手机上试播，检查最后一帧",
            ),
            "order-service" => self.pick(
                "Attach the double-click regression test",
                "附上连点下单的回归测试结果",
            ),
            "order-hub" => self.pick("Check a purchase submitted twice", "复查一笔重复提交的订单"),
            "stock-hold" => self.pick("Check who got the last item", "核对最后一件商品卖给了谁"),
            "pay-guard" => self.pick(
                "Compare the bank statement and receipts",
                "比对银行流水和付款回执",
            ),
            "pick-wave" => self.pick(
                "Compare the stock and payment lists",
                "逐笔比对备货单和付款回执",
            ),
            "label-desk" => self.pick(
                "Compare the original and reprinted label",
                "比对补打前后的快递单号",
            ),
            "ship-notice" => self.pick(
                "Match sent messages to the courier list",
                "比对已发短信和快递清单",
            ),
            _ => m.acceptance().evidence,
        }
    }
    pub fn file(self, file: &str) -> &str {
        match file {
            "lines.csv" => self.pick("Order list", "订单清单"),
            "orders.json" => self.pick("Amounts due", "应付金额"),
            "holds.csv" => self.pick("Stock list", "备货单"),
            "auth.ndj" => self.pick("Receipts", "付款回执"),
            "boxes.csv" => self.pick("Parcel list", "包裹清单"),
            "packed.csv" => self.pick("Packed orders", "已打包订单"),
            "track.csv" => self.pick("Tracking numbers", "快递单号"),
            _ => file,
        }
    }
    pub fn stage(self, m: &MissionSpec, stage: PipelineStage) -> &'static str {
        if let Some(plan) = &m.local {
            return plan.profile.stage(self, stage);
        }
        let stages = match m.id.as_str() {
            "store-video" => [
                ("Script", "文案"),
                ("Art", "画面"),
                ("Edit", "剪辑"),
                ("Player", "播放"),
                ("Preview", "试播"),
            ],
            "order-service" => [
                ("Triage", "需求"),
                ("Develop", "开发"),
                ("API", "接口"),
                ("Frontend", "前端"),
                ("Test", "测试"),
            ],
            _ => [
                ("Plan", "准备"),
                ("Process", "处理"),
                ("Share", "交接"),
                ("Update", "更新"),
                ("Check", "核对"),
            ],
        };
        let (en, zh) = stages[PipelineStage::ALL
            .iter()
            .position(|&st| st == stage)
            .unwrap_or(0)];
        self.pick(en, zh)
    }
    pub fn review(self, stage: ReviewStage) -> &'static str {
        match stage {
            ReviewStage::Review => self.pick("Review", "审核"),
            ReviewStage::Changes => self.pick("Changes", "退回修改"),
            ReviewStage::Recheck => self.pick("Recheck", "再次审核"),
            ReviewStage::Approved => self.pick("Approved", "已通过"),
        }
    }
    pub fn board(self, id: &str) -> &'static str {
        match id {
            "kanban" => self.pick("Kanban", "看板"),
            "stories" => self.pick("Story Tree", "故事树"),
            "explore" => self.pick("Explore", "探索"),
            _ => self.pick("World Tree", "世界树"),
        }
    }
    pub fn category(self, s: &Scene) -> &'static str {
        self.pick(
            s.category,
            match s.id {
                "simple" => "简单任务",
                "software" => "软件开发",
                "parallel" => "多项目并行",
                "handoff" => "团队交接",
                _ => "跨公司协作",
            },
        )
    }
    pub fn title(self, s: &Scene) -> &'static str {
        self.pick(
            s.title,
            match s.id {
                "simple" => "店铺促销短片",
                "software" => "订单系统升级",
                "parallel" => "开店准备",
                "handoff" => "接单与备货",
                _ => "从下单到发货",
            },
        )
    }
    pub fn objective(self, s: &Scene) -> &'static str {
        self.pick(
            s.objective,
            match s.id {
                "simple" => "写文案、画分镜、剪短片，三人接力完成周末促销视频",
                "software" => "修复顾客重复下单，跟进开发、测试、代码审查和上线",
                "parallel" => "接单、库存和通知团队分别做准备，互不等待",
                "handoff" => "销售把订单清单交给库存团队，库存团队按清单留货",
                _ => "商店接单，银行确认付款，仓库打包，快递揽件后通知买家",
            },
        )
    }
    pub fn outcome(self, s: &Scene) -> &'static str {
        self.pick(
            s.outcome,
            match s.id {
                "simple" => "店铺促销短片已完成，可以播放",
                "software" => "修复已上线，顾客连点两次也只会生成一笔订单",
                "parallel" => "三个项目均已准备就绪",
                "handoff" => "库存团队已按清单留货",
                _ => "每件已发出的包裹都已通知买家",
            },
        )
    }
}

impl Language {
    pub fn repair(self, job: crate::sim::atlas::Repair) -> &'static str {
        use super::atlas::Recovery::*;
        match (job.incident.kind, job.verifying()) {
            (Replay, false) => self.pick("Remove repeats", "去掉重复回执"),
            (Replay, true) => self.pick("Check receipts", "复核付款回执"),
            (Rebuild, false) => self.pick("Find missing ID", "补齐快递单号"),
            (Rebuild, true) => self.pick("Check tracking", "复核快递单号"),
        }
    }
    pub fn issue(self, file: &str) -> &'static str {
        if file == "auth.ndj" {
            self.pick("One payment was reported twice", "一笔付款收到了两张回执")
        } else {
            self.pick(
                "A parcel is missing its tracking number",
                "一个包裹缺少快递单号",
            )
        }
    }
    pub fn phase(self, phase: crate::collab::work::ProjectPhase) -> &'static str {
        use crate::collab::work::ProjectPhase::*;
        match phase {
            Working => self.pick("Working", "进行中"),
            Review => self.pick("Review", "审核中"),
            Fix => self.pick("Fixing", "处理中"),
            Waiting => self.pick("Waiting", "等待中"),
            Shipped => self.pick("Done", "已完成"),
        }
    }
    pub fn status(
        self,
        job: crate::collab::work::Assignment,
        node: &crate::collab::CollabNode<'_>,
    ) -> &'static str {
        use crate::{
            collab::{FlowLane, work::Assignment::*},
            sim::TaskAlert,
        };
        match job {
            Repair(r) if r.job.verifying() => self.pick("Checking", "复核中"),
            Repair(_) => self.pick("Fixing", "修正中"),
            Intake(_) => self.pick("Waiting", "等待中"),
            Check(j) => self.review(j.stage),
            Build => match node.alert {
                Some(TaskAlert::Blocked(_)) => self.pick("Blocked", "受阻"),
                Some(TaskAlert::Failed(_)) => self.pick("Failed", "未通过"),
                Some(TaskAlert::Retrying(_)) => self.pick("Retry", "重试中"),
                None => match node.lane {
                    FlowLane::Blocked => self.pick("Queued", "待开始"),
                    FlowLane::InProgress => self.pick("Working", "进行中"),
                    FlowLane::VerifyingHandoff => self.pick("Checking", "核对中"),
                    FlowLane::MergedDone => self.pick("Done", "已完成"),
                },
            },
        }
    }
    pub fn assignment(
        self,
        m: &MissionSpec,
        worker: usize,
        job: crate::collab::work::Assignment,
    ) -> &str {
        use crate::collab::work::Assignment::*;
        match job {
            Build => self.task(m, worker),
            Check(j) if j.stage == ReviewStage::Changes => {
                self.pick("Add evidence", "补充核对结果")
            }
            Check(_) if m.id == "order-service" => self.pick("Review the fix", "审查修复代码"),
            Check(_) => self.pick("Check results", "审核成果"),
            Repair(r) => self.repair(r.job),
            Intake(d) => self.file(d.file),
        }
    }
}

impl Language {
    pub fn explanation(self, m: &MissionSpec, worker: usize) -> &str {
        if let Some(plan) = &m.local {
            return plan
                .label(worker)
                .unwrap_or_else(|| plan.default_task(self, worker).1);
        }
        if self == Self::En {
            return m
                .role_pool()
                .get(worker)
                .map_or("Task", |&r| m.task(r).title);
        }
        let details: &[&str] = match m.id.as_str() {
            "store-video" => &[
                "写清周末买两只马克杯，第二件半价",
                "画出两只马克杯和优惠价，让顾客看懂折扣",
                "把分镜剪成八秒短片，结尾停留两秒展示优惠",
                "让音乐在折扣出现时减弱，突出旁白",
                "检查手机上能否正常播放短片",
                "试播成片，确认折扣和活动日期正确",
            ],
            "order-service" => &[
                "在结账页连续点击两次，记录重复生成的订单",
                "收到同一笔下单请求时，返回已保存的订单",
                "让下单接口在重试时返回原来的订单号",
                "提交订单后暂时禁用按钮，等待服务器响应",
                "模拟顾客连点两次，检查最终只有一笔订单",
                "给每笔结账请求加唯一约束，防止重复写入",
                "请求超时后沿用原来的订单标识重试",
                "检查同一份订单表导入两次是否会重复入库",
                "重复下单次数突然上升时通知值班人员",
                "在接口文档中写清请求标识的使用方法",
                "将短时间内收到的相同请求合并处理",
                "检查过去的销售记录里是否有重复订单",
                "在发布说明中写明网络超时后的处理方式",
                "验证顾客无法通过订单号查看他人收据",
                "桌面应用从休眠恢复后仍沿用原来的订单号",
                "手机重新联网时只提交一次原来的订单",
                "对比修复上线前后每小时的下单量",
                "模拟高峰期下单并测量结账响应速度",
                "记录每次超时重试的时间和返回结果",
                "先让少量顾客使用新版，检查能否回退",
                "汇总客服收到的重复扣单反馈",
                "检查两次请求同时到达时能否正确去重",
                "用旧版应用检查下单接口返回的收据",
                "确保读屏软件只播报一次下单成功",
            ],
            "order-hub" => &[
                "识别同一位顾客重复提交的购物车",
                "去掉重复订单，再计算应付金额",
                "整理每笔订单的商品、数量和收货人",
                "在订单页展示已接单的购物车",
                "模拟网页超时后再次提交同一笔订单",
                "在顾客再次提交时保留原始收据",
                "按下单记录找回顾客的购买凭证",
                "核对每种商品需要准备的件数",
            ],
            "stock-hold" => &[
                "确定未付款订单可以保留多久",
                "按清单为买家预留商品，缺货时整单退回",
                "向仓库发送仍在有效期内的备货单",
                "标记库存不足的货架",
                "模拟两位顾客同时购买最后一件货",
                "记录每笔订单的商品预留位置",
                "让买家查到商品保留到什么时候",
                "扣除已预留的商品再统计可售库存",
            ],
            "pay-guard" => &[
                "把银行记录逐笔对应到买家的订单",
                "排除银行重复发送的付款回执",
                "把已确认的付款记录按订单整理好",
                "区分付款失败和等待银行确认的订单",
                "模拟银行超时后再次返回付款结果",
                "保留每笔付款第一次收到的有效凭证",
                "查询当前付款状态，避免再次扣款",
                "按分累加付款金额，核对当天总额",
            ],
            "pick-wave" => &[
                "确认打包前需要备货单和付款回执",
                "只挑出已留货且已付款的订单",
                "整理已打包商品及对应的包裹清单",
                "按货架位置分配拣货任务",
                "核对每个包裹的商品和付款记录",
                "每笔可发货的订单只登记一个包裹",
                "按仓库通道查找待发货的包裹",
                "为每笔订单选出合适的包装箱",
            ],
            "label-desk" => &[
                "确认收货地址完整，包裹可以投递",
                "按重量和寄送地区计算运费",
                "把每个包裹的快递单号发给商店",
                "打印前检查地址和寄送地区",
                "重新打印破损面单时沿用原来的单号",
                "把快递回执和包裹一一对应",
                "找出需要重新打印的快递面单",
                "检查面单上的条码可以正常扫描",
            ],
            "ship-notice" => &[
                "等包裹和单号都齐备后再发消息",
                "把已打包订单与快递单号一一匹配",
                "给每位买家发送正确的物流链接",
                "在订单页面显示快递公司的查询入口",
                "检查重发消息时买家只收到一次通知",
                "记录每件包裹上一次发出的消息",
                "让买家看到最新的物流记录",
                "按收货地区统计待发送的消息",
            ],
            _ => &[],
        };
        details
            .get(worker)
            .copied()
            .unwrap_or_else(|| self.task(m, worker))
    }
    pub fn problem(self, detail: &'static str) -> &'static str {
        if self == Self::En {
            return detail;
        }
        if let Some(localized) = crate::local::Profile::translate_issue(detail, self) {
            return localized;
        }
        match detail {
            "Title outside the safe area" => "标题超出手机画面",
            "Reframe the title inside the delivery margins." => "把标题移回画面中央",
            "Audio drifts by two frames" => "旁白和画面没有对齐",
            "Align the source timecodes and render again." => "对齐旁白后重新剪辑",
            "Missing required field" => "缺少必要信息",
            "Restore the required field in the specification." => "补齐要求中的必要信息",
            "No retry rule for timeouts" => "还没说明超时后如何重试",
            "Two clicks created two orders" => "连点两次产生了两笔订单",
            "The retry returned a new receipt" => "重试后返回了新的收据",
            "No cart key on mobile" => "手机订单缺少购物车信息",
            "One retry produced two orders" => "一次重试产生了两笔订单",
            "Missing final line item" => "订单清单漏掉最后一件商品",
            "Stores disagree on hold time" => "各门店的留货时间不一致",
            "Last unit promised twice" => "最后一件货留给了两位买家",
            "Expired hold reached picking" => "已过期的预留记录进入拣货单",
            "Receipt missing its currency" => "付款回执缺少币种",
            "Repeated authorization receipt" => "同一笔付款有两张回执",
            "Out of order bank event" => "银行的旧记录覆盖了新记录",
            "Hold IDs use different formats" => "备货单上的订单号格式不一致",
            "Two cartons for one receipt" => "同一笔付款生成两个包裹",
            "Manifest sent before the last scan" => "还没扫完就发送了包裹清单",
            "Booking request has no carton ID" => "揽件单上缺少包裹信息",
            "Wrong weight tier at one kilo" => "一公斤的包裹运费有误",
            "Tracking number lost on retry" => "重新揽件后快递单号丢失",
            "Channel preference is missing" => "未选择通知方式",
            "Premature shipment message" => "还没发货就通知了买家",
            "Repeated delivery notification" => "发货通知发了两次",
            "State what happens after a timeout." => "补充超时重试规则",
            "Reuse the existing order on retry." => "重试时返回原来的订单",
            "Return the saved receipt." => "返回原来的收据",
            "Require a client key before accepting a cart." => "接单前核对购物车信息",
            "Reuse the saved receipt for that checkout key." => "返回这笔购买的原始收据",
            "Close the item stream after the last cart line." => "补发最后一件商品的记录",
            "Use a single expiry time for the whole order." => "统一整笔订单的留货时间",
            "Reserve all lines inside one inventory transaction." => "把整笔订单的商品一次留齐",
            "Filter the export by the current batch cutoff." => "剔除已过期的备货记录",
            "Include the currency on every payment intent." => "补齐付款币种",
            "Reuse the first authorization per intent." => "只保留第一张有效回执",
            "Ignore an older gateway sequence on receipt." => "忽略较早的银行记录",
            "Agree on the checkout ID as the join key." => "按统一的订单号核对",
            "Join on unique order IDs before packing." => "打包前按订单号去重",
            "Seal the pick wave before exporting cartons." => "等所有商品扫完再发清单",
            "Carry the carton ID across the carrier adapter." => "补齐揽件单上的包裹信息",
            "Select rates using whole grams." => "改用克为单位计算运费",
            "Reuse the tracking ID on the first booking." => "找回首次揽件的快递单号",
            "Use the channel chosen on the checkout page." => "按买家下单时选择的方式通知",
            "Wait for tracking and packing receipts together." => "核对包裹和快递单号再发送",
            "Record the notice key before sending again." => "重发前确认是否已发送",
            _ => detail,
        }
    }
}

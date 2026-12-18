//! Work vocabulary belongs to the shift, including checks and handoffs.
//! The same five stages power the cards, the tree and the detailed report.
use crate::content::{CheckScenario, Language, PipelineStage};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, clap::ValueEnum,
)]
#[serde(rename_all = "lowercase")]
pub enum Profile {
    #[value(alias = "inventory", alias = "stock")]
    Warehouse,
    Receiving,
    Packing,
    Sales,
    Support,
    Office,
    Software,
}

type CopyPair = (&'static str, &'static str);
fn tr(l: Language, pair: CopyPair) -> &'static str {
    l.pick(pair.0, pair.1)
}

struct Step {
    stage: CopyPair,
    title: CopyPair,
    detail: CopyPair,
    output: CopyPair,
}
struct Workflow {
    name: CopyPair,
    goal: CopyPair,
    unit: CopyPair,
    volume: u32,
    rule: CopyPair,
    proof: CopyPair,
    issue: CopyPair,
    fix: CopyPair,
    steps: [Step; 5],
}

impl Profile {
    pub const BUSINESS: [Self; 6] = [
        Self::Warehouse,
        Self::Receiving,
        Self::Packing,
        Self::Sales,
        Self::Support,
        Self::Office,
    ];
    pub const ALL: [Self; 7] = [
        Self::Warehouse,
        Self::Receiving,
        Self::Packing,
        Self::Sales,
        Self::Support,
        Self::Office,
        Self::Software,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::Warehouse => "warehouse",
            Self::Receiving => "receiving",
            Self::Packing => "packing",
            Self::Sales => "sales",
            Self::Support => "support",
            Self::Office => "office",
            Self::Software => "software",
        }
    }

    fn workflow(self) -> &'static Workflow {
        match self {
            Self::Warehouse => &COUNT,
            Self::Receiving => &RECEIVE,
            Self::Packing => &PACK,
            Self::Sales => &ORDERS,
            Self::Support => &SERVICE,
            Self::Office => &OFFICE,
            Self::Software => &DEVELOPMENT,
        }
    }
    pub fn volume(self) -> u32 {
        self.workflow().volume
    }
    pub fn name(self, l: Language) -> &'static str {
        tr(l, self.workflow().name)
    }
    pub fn goal(self, l: Language) -> &'static str {
        tr(l, self.workflow().goal)
    }
    pub fn unit(self, l: Language) -> &'static str {
        tr(l, self.workflow().unit)
    }
    pub fn rule(self, l: Language) -> &'static str {
        tr(l, self.workflow().rule)
    }
    pub fn proof(self, l: Language) -> &'static str {
        tr(l, self.workflow().proof)
    }
    pub fn issue(self, l: Language) -> &'static str {
        tr(l, self.workflow().issue)
    }
    pub fn fix(self, l: Language) -> &'static str {
        tr(l, self.workflow().fix)
    }
    pub fn task(self, l: Language, i: usize) -> &'static str {
        tr(
            l,
            self.workflow()
                .steps
                .get(i)
                .map_or_else(|| EXTRA[(i - 5) % EXTRA.len()].1, |s| s.title),
        )
    }
    pub fn detail(self, l: Language, i: usize) -> &'static str {
        self.workflow()
            .steps
            .get(i)
            .map_or_else(|| self.task(l, i), |s| tr(l, s.detail))
    }
    pub fn output(self, l: Language, i: usize) -> &'static str {
        tr(l, self.workflow().steps[i.min(4)].output)
    }
    pub fn stage(self, l: Language, stage: PipelineStage) -> &'static str {
        tr(l, self.workflow().steps[stage as usize].stage)
    }
    pub fn check(self) -> CheckScenario {
        CheckScenario {
            command: "Review the work list",
            problem: self.issue(Language::En),
            recovery: self.fix(Language::En),
        }
    }
    pub fn translate_issue(detail: &'static str, l: Language) -> Option<&'static str> {
        Self::ALL.iter().find_map(|p| {
            if detail == p.issue(Language::En) {
                Some(p.issue(l))
            } else if detail == p.fix(Language::En) {
                Some(p.fix(l))
            } else {
                None
            }
        })
    }
}

static DEVELOPMENT: Workflow = Workflow {
    name: ("Software development", "软件开发"),
    goal: (
        "Import a file safely, even after a retry",
        "让同一文件重复导入时也能安全完成",
    ),
    unit: ("builds", "构建"),
    volume: 1,
    rule: (
        "Importing twice leaves one copy of each row",
        "同一文件导入两次，每条记录只保留一份",
    ),
    proof: (
        "Attach the retry test and a sample import report",
        "附上重试测试和导入结果样例",
    ),
    issue: ("A retry inserted duplicate rows", "重试后出现重复记录"),
    fix: (
        "Check the row key before saving and replay the import",
        "写入前检查记录是否存在，再回放导入流程",
    ),
    steps: [
        Step {
            stage: ("Triage", "需求"),
            title: ("Define import rules", "梳理导入规则"),
            detail: (
                "Agree on how to handle empty rows and repeated uploads",
                "明确空行和重复上传的处理方式",
            ),
            output: ("Import rules", "导入规则"),
        },
        Step {
            stage: ("Develop", "开发"),
            title: ("Handle retries", "处理重复导入"),
            detail: (
                "Look up each record before writing it to storage",
                "写入前先检查同一条记录是否已存在",
            ),
            output: ("Import routine", "导入逻辑"),
        },
        Step {
            stage: ("API", "接口"),
            title: ("Return a summary", "返回导入结果"),
            detail: (
                "Report how many rows were added or skipped",
                "接口分别返回新增和跳过的记录数",
            ),
            output: ("Response", "接口结果"),
        },
        Step {
            stage: ("Interface", "界面"),
            title: ("Show skipped rows", "标出跳过的行"),
            detail: (
                "Display skipped rows alongside the reason for each one",
                "在导入结果中逐行说明跳过原因",
            ),
            output: ("Import report", "导入报告"),
        },
        Step {
            stage: ("Test", "测试"),
            title: ("Retry the import", "回归测试"),
            detail: (
                "Import the same sample twice and compare the saved rows",
                "将同一份样表导入两次，检查记录是否重复",
            ),
            output: ("Test results", "测试结果"),
        },
    ],
};

static COUNT: Workflow = Workflow {
    name: ("Stock count", "库存盘点"),
    goal: (
        "Match stock on the shelves to the inventory ledger",
        "核对货架实物和库存账，交班前处理盘点差异",
    ),
    unit: ("bins", "库位"),
    volume: 120,
    rule: (
        "Every bin matches the ledger after recounting",
        "复盘后每个库位的实物与账面数量一致",
    ),
    proof: (
        "Attach the signed recount sheet",
        "附上复盘签字单和差异处理记录",
    ),
    issue: (
        "The shelf count differs from the ledger",
        "货架数量与账面不符",
    ),
    fix: (
        "Count the bin again and check recent moves",
        "重新清点该库位，核对最近的移库记录",
    ),
    steps: [
        Step {
            stage: ("Plan", "准备"),
            title: ("List storage bins", "整理库位清单"),
            detail: (
                "Group the bins by aisle and flag recent transfers",
                "按通道整理货位，标记刚移过库的商品",
            ),
            output: ("Bin list", "库位清单"),
        },
        Step {
            stage: ("Count", "初盘"),
            title: ("Count the shelves", "清点货架实物"),
            detail: (
                "Scan each shelf label and record the actual count",
                "逐个扫描货架标签，登记实物数量",
            ),
            output: ("Count sheet", "实盘表"),
        },
        Step {
            stage: ("Compare", "对账"),
            title: ("Compare the ledger", "核对库存账"),
            detail: (
                "Compare the count sheet with the balance for each bin",
                "逐库位比对实盘表与账面结存，列出差异",
            ),
            output: ("Differences", "差异清单"),
        },
        Step {
            stage: ("Recount", "复盘"),
            title: ("Recount exceptions", "复盘差异库位"),
            detail: (
                "Recount flagged bins and verify transfers before correcting stock",
                "复查差异库位，确认移库记录后再调整结存",
            ),
            output: ("Recount sheet", "复盘签字单"),
        },
        Step {
            stage: ("Close", "交班"),
            title: ("Close the count", "交接盘点结果"),
            detail: (
                "Check that each discrepancy has a signed explanation",
                "逐项检查差异原因和复盘签字，整理交班记录",
            ),
            output: ("Shift record", "盘点交班表"),
        },
    ],
};

static RECEIVE: Workflow = Workflow {
    name: ("Goods receiving", "到货入库"),
    goal: (
        "Match delivered cases to purchase orders before putaway",
        "核对到货数量与采购单，验收后安排上架",
    ),
    unit: ("cases", "箱"),
    volume: 80,
    rule: (
        "Every accepted case has a receiving record and a bin",
        "每个验收通过的箱子都有入库记录和货位",
    ),
    proof: (
        "Attach the receiving and putaway records",
        "附上验收记录和上架确认单",
    ),
    issue: (
        "Case label does not match the delivery note",
        "箱标与送货单不符",
    ),
    fix: (
        "Set the case aside and verify the batch label",
        "暂存待查箱，重新核对到货批次",
    ),
    steps: [
        Step {
            stage: ("Plan", "预约"),
            title: ("Check arrivals", "整理到货预约"),
            detail: (
                "Group today's purchase orders by delivery slot",
                "按预约时段整理今天的采购到货单",
            ),
            output: ("Arrival list", "到货清单"),
        },
        Step {
            stage: ("Unload", "收货"),
            title: ("Count cases", "核点收货箱数"),
            detail: (
                "Scan case labels and compare quantities to the delivery note",
                "扫描箱标，核对送货单上的箱数",
            ),
            output: ("Receiving sheet", "收货记录"),
        },
        Step {
            stage: ("Inspect", "验收"),
            title: ("Inspect deliveries", "验收批次和包装"),
            detail: (
                "Check batch labels and set damaged cases aside",
                "核对批次，单独登记外箱破损的货物",
            ),
            output: ("Inspection sheet", "验收单"),
        },
        Step {
            stage: ("Store", "上架"),
            title: ("Assign shelf space", "分配上架货位"),
            detail: (
                "Put accepted goods in the assigned bins and scan the shelf labels",
                "把验收通过的货物放到指定货位并扫码确认",
            ),
            output: ("Putaway list", "上架确认单"),
        },
        Step {
            stage: ("Post", "入账"),
            title: ("Post receipts", "登记入库数量"),
            detail: (
                "Compare receiving records to putaway scans and update the ledger",
                "核对收货和上架记录，更新库存账",
            ),
            output: ("Stock receipt", "入库单"),
        },
    ],
};

static PACK: Workflow = Workflow {
    name: ("Packing orders", "拣货打包"),
    goal: (
        "Pick, pack and check each parcel before dispatch",
        "按出库单拣货打包，交运前核对包裹和面单",
    ),
    unit: ("parcels", "包裹"),
    volume: 160,
    rule: (
        "Every parcel matches one order and one label",
        "每个包裹的商品和面单都与订单一致",
    ),
    proof: (
        "Attach the packing and pickup scans",
        "附上打包复核和交运扫描记录",
    ),
    issue: (
        "The picked quantity does not match the order",
        "拣货数量与出库单不符",
    ),
    fix: (
        "Count the items again before sealing the parcel",
        "重新核对商品和数量，再封箱",
    ),
    steps: [
        Step {
            stage: ("Group", "分单"),
            title: ("Group picking slips", "按库区分拣货单"),
            detail: (
                "Sort packing orders by aisle and dispatch time",
                "按库区和最晚发货时间整理出库单",
            ),
            output: ("Picking slips", "拣货单"),
        },
        Step {
            stage: ("Pick", "拣货"),
            title: ("Pick the items", "按单拣货"),
            detail: (
                "Scan the shelf and the item, then verify the quantity",
                "扫描货位和商品条码，按单核对数量",
            ),
            output: ("Picked items", "拣货记录"),
        },
        Step {
            stage: ("Pack", "打包"),
            title: ("Pack each parcel", "核对商品装箱"),
            detail: (
                "Match the contents to the slip and choose a suitable carton",
                "核对商品明细，按体积选箱并填充保护材料",
            ),
            output: ("Packing sheet", "装箱明细"),
        },
        Step {
            stage: ("Label", "贴单"),
            title: ("Check labels", "核对快递面单"),
            detail: (
                "Scan each parcel and match it with a single label",
                "逐件扫描包裹，检查是否贴错或重复贴单",
            ),
            output: ("Label log", "面单记录"),
        },
        Step {
            stage: ("Dispatch", "交运"),
            title: ("Record dispatch", "复核交运清单"),
            detail: (
                "Match sealed parcels to the pickup manifest",
                "清点已封箱的包裹，核对交接清单后签字",
            ),
            output: ("Manifest", "交运清单"),
        },
    ],
};

static ORDERS: Workflow = Workflow {
    name: ("Sales orders", "销售跟单"),
    goal: (
        "Check each order and confirm the promised delivery date",
        "核对销售订单，确认交付时间并跟进客户反馈",
    ),
    unit: ("orders", "订单"),
    volume: 60,
    rule: (
        "Each confirmed order has one agreed delivery date",
        "每笔确认的订单都有双方认可的交付日期",
    ),
    proof: (
        "Attach the latest confirmation for each change",
        "附上变更后的订单和客户确认记录",
    ),
    issue: ("Two delivery dates are on file", "同一笔订单有两个交付日期"),
    fix: (
        "Check the latest reply and correct the schedule",
        "核对最近一次回复，修正交付排期",
    ),
    steps: [
        Step {
            stage: ("Intake", "收单"),
            title: ("Collect requests", "整理客户需求"),
            detail: (
                "Collect requests and mark changes to existing orders",
                "汇总新需求，标出对已有订单的修改",
            ),
            output: ("Requests", "需求清单"),
        },
        Step {
            stage: ("Check", "核单"),
            title: ("Check order lines", "核对订单明细"),
            detail: (
                "Compare quantities and prices with the agreed quote",
                "对照报价核对数量和单价",
            ),
            output: ("Order list", "订单明细"),
        },
        Step {
            stage: ("Plan", "排期"),
            title: ("Plan deliveries", "核实交付时间"),
            detail: (
                "Check availability against the promised dates",
                "结合供货情况，核实承诺的交付时间",
            ),
            output: ("Delivery plan", "交付计划"),
        },
        Step {
            stage: ("Confirm", "回访"),
            title: ("Confirm changes", "跟进客户确认"),
            detail: (
                "Record confirmation of any changes to the order",
                "登记客户对订单变更的确认结果",
            ),
            output: ("Confirmations", "确认记录"),
        },
        Step {
            stage: ("Close", "归档"),
            title: ("Update order book", "更新跟单台账"),
            detail: (
                "Match the order book to the confirmed schedule",
                "核对排期和客户回复，更新跟单台账",
            ),
            output: ("Order book", "跟单台账"),
        },
    ],
};

static SERVICE: Workflow = Workflow {
    name: ("Service requests", "客服工单"),
    goal: (
        "Resolve incoming requests and confirm the outcome with customers",
        "分类处理客户问题，回访确认处理结果",
    ),
    unit: ("tickets", "工单"),
    volume: 48,
    rule: (
        "Every resolved request has a recorded outcome",
        "每张已处理的工单都有明确的处理结果",
    ),
    proof: (
        "Include the reply and the follow-up record",
        "附上处理回复和回访记录",
    ),
    issue: ("The same request was logged twice", "同一个问题被重复登记"),
    fix: (
        "Combine the two records and keep the latest reply",
        "合并重复工单，保留最新回复",
    ),
    steps: [
        Step {
            stage: ("Log", "受理"),
            title: ("Log new requests", "登记客户问题"),
            detail: (
                "Record the issue and the expected outcome",
                "登记问题和客户希望得到的处理结果",
            ),
            output: ("Intake log", "受理记录"),
        },
        Step {
            stage: ("Sort", "分派"),
            title: ("Triage requests", "分类分派工单"),
            detail: (
                "Group similar issues and prioritize overdue replies",
                "归类相似问题，优先分派即将超时的工单",
            ),
            output: ("Work queue", "分派清单"),
        },
        Step {
            stage: ("Reply", "处理"),
            title: ("Prepare replies", "核实并回复"),
            detail: (
                "Check the history and send a proposed resolution",
                "核对历史记录，说明可行的解决办法",
            ),
            output: ("Replies", "回复记录"),
        },
        Step {
            stage: ("Call", "回访"),
            title: ("Follow up", "跟进回访结果"),
            detail: (
                "Follow up and reopen unresolved issues",
                "回访客户，重新处理尚未解决的问题",
            ),
            output: ("Follow-up log", "回访记录"),
        },
        Step {
            stage: ("Close", "结单"),
            title: ("Close requests", "复核结单"),
            detail: (
                "Check the outcome before closing each case",
                "复核回复和回访结果后结单",
            ),
            output: ("Closed cases", "结单清单"),
        },
    ],
};

static OFFICE: Workflow = Workflow {
    name: ("Daily work", "日常事务"),
    goal: (
        "Organize the work list and check the results before handoff",
        "整理待办清单，跟进事项并在交接前核对结果",
    ),
    unit: ("items", "事项"),
    volume: 32,
    rule: (
        "Every completed item has a recorded result",
        "每件已办事项都有结果记录",
    ),
    proof: ("Attach the verified checklist", "附上核对过的清单"),
    issue: (
        "A result is missing from the checklist",
        "清单里有一项缺少结果",
    ),
    fix: (
        "Review the entry and fill in the missing result",
        "核对该项的处理记录，补齐结果",
    ),
    steps: [
        Step {
            stage: ("Plan", "整理"),
            title: ("Collect tasks", "整理待办清单"),
            detail: (
                "Collect today's items and check what is due",
                "汇总今天的事项并核对完成时限",
            ),
            output: ("Work list", "待办清单"),
        },
        Step {
            stage: ("Sort", "分派"),
            title: ("Set priorities", "按轻重缓急分工"),
            detail: (
                "Assign each item to one person and agree on a time",
                "确定每项工作的负责人和完成时间",
            ),
            output: ("Assignments", "分工表"),
        },
        Step {
            stage: ("Work", "办理"),
            title: ("Handle requests", "办理待办事项"),
            detail: (
                "Handle outstanding items and note any exceptions",
                "按优先级推进工作，登记需要协商的问题",
            ),
            output: ("Progress notes", "处理记录"),
        },
        Step {
            stage: ("Check", "核对"),
            title: ("Check results", "核对办理结果"),
            detail: (
                "Check the outcomes and flag missing information",
                "逐项检查结果，标记资料不全的记录",
            ),
            output: ("Results", "结果清单"),
        },
        Step {
            stage: ("Close", "交接"),
            title: ("Prepare handoff", "交接工作记录"),
            detail: (
                "Confirm the handoff and file the completed list",
                "确认交接对象，归档办结清单",
            ),
            output: ("Handoff notes", "交接记录"),
        },
    ],
};

impl super::Plan {
    /// Keep a checklist in reading order. Reserve its first and last
    /// tasks for planning and sign-off, grouping adjacent middle tasks
    /// into at most three parallel teams.
    pub(crate) fn stage_for(&self, i: usize) -> PipelineStage {
        let n = self.checklist.len();
        if self.software.is_some() && n == 0 {
            return crate::content::atlas::ATLAS_ROLES
                [i % crate::content::atlas::ATLAS_ROLES.len()]
            .stage;
        }
        if n > 5 && i < n {
            return if i == 0 {
                PipelineStage::SpecArch
            } else if i == n - 1 {
                PipelineStage::QaInfra
            } else {
                PipelineStage::ALL[1 + 3 * (i - 1) / (n - 2)]
            };
        }
        PipelineStage::ALL
            .get(i)
            .copied()
            .unwrap_or_else(|| EXTRA[(i - 5) % EXTRA.len()].0)
    }
}

use PipelineStage::{
    ApiSdk as Compare, CoreEngine as Record, QaInfra as Finish, SpecArch as Plan, UiDocs as Correct,
};
const EXTRA: [(PipelineStage, CopyPair); 19] = [
    (Record, ("Check quantities", "复查数量")),
    (Correct, ("Follow up changes", "跟进变更")),
    (Plan, ("Check dates", "核对日期")),
    (Finish, ("Verify signatures", "检查签收")),
    (Compare, ("Review exceptions", "复核异常")),
    (Record, ("Check labels", "复查标签")),
    (Compare, ("Remove duplicates", "清理重复记录")),
    (Correct, ("Update notes", "补充备注")),
    (Plan, ("Check attachments", "核对附件")),
    (Plan, ("Confirm deadlines", "确认时限")),
    (Compare, ("Check totals", "复算合计")),
    (Plan, ("Tag urgent work", "标记急件")),
    (Plan, ("Check references", "核实来源")),
    (Compare, ("Match records", "匹配记录")),
    (Correct, ("Check missing items", "补查遗漏")),
    (Compare, ("Recheck samples", "抽查样本")),
    (Finish, ("Record transfers", "登记交接")),
    (Correct, ("Prepare summary", "准备汇总")),
    (Plan, ("Review documents", "复核单据")),
];

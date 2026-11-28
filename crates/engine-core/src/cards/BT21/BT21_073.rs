//! BT21-073 Charismon（カリスモン） — Digimon / Purple·Black / Lv.5 / DP 8000 / play 8 / Ult./Appmon / Social /
//!   [Mind Control].
//! Digivolve: 紫黒 Lv.4から4; 全 超から4 (rainbow circle; no color restriction).
//! [Effect]
//!   [Special Digivolution Condition] [App Fusion] [Sociamon] & [Gossipmon]: Cost 0 (If 2 such cards
//!     are linked together, stack the link card on top and digivolve.)
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] You may link 1 level 4 or lower Digimon card from your trash or this
//!     Digimon's digivolution cards to this Digimon without paying the cost.
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, give 1 of your opponent's Digimon
//!     "[Start of Your Main Phase] This Digimon attacks." until their turn ends.
//!   [Link DP] +4000 DP
//! [Link Effect]
//!   ＜Link＞ [Appmon] trait: Cost 3
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area, by trashing 1 of this
//!     Digimon's link cards, it doesn't leave.
//! [Security] (none)
//!
//! References: Q4581, Q4583, Q5000, §10-1, §15-7, §8-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_073::GRANT_TARGET;
use crate::decision::prompt::catalog::bt21_073::LINK_GATE;
use crate::decision::prompt::catalog::bt21_073::LINK_PICK;
use crate::decision::prompt::catalog::bt21_073::PREVENT_GATE;

/// `[On Play]/[When Digivolving]`: optionally link 1 Lv≤4 Digimon card from the TRASH or this Digimon's
/// digivolution cards to SELF for free (§10-1 link condition still validated — Q4581).
fn link_le4_from_trash_free(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };

    let accept = |c: &CardId| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4)
        }) && ctx.link_condition_ok(c, ctx.controller, &host) // Q4581: must carry ＜Link＞
    };
    let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.trash(ctx.controller).iter().enumerate() {
            if accept(c) {
                cands.push((LinkCandidate::Trash(i), c.clone()));
            }
        }
    }
    if let Some(inst) = ctx.game.instance(&host) {
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            if accept(c) {
                cands.push((LinkCandidate::OwnStack(si), c.clone()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LINK_GATE, |ctx| {
        let requests: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
        let Some((_, source)) = ctx
            .choose_link_sources_prompt(ctx.self_iid.clone(), &requests, (1, 1), &LINK_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::LinkCardWithPayment {
            host,
            source,
            payment: Payment::WithoutPaying, // 「コストを支払わずに」
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// N7 `[Your Turn][Once Per Turn]` "when THIS Digimon (the host) gets linked, give 1 opp Digimon the
/// granted force-attack until their turn ends" (BT21-077 grant idiom).
fn when_linked_grant_force_attack(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| Some(m.host.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_TARGET)?
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![Op::GrantEffect {
        targets: vec![target],
        source: "BT21-073".to_string(),
        effect_idx: 3, // the granted force-attack body below
        expires: dur,
    }]))
}

/// The GRANTED "[Start of Your Main Phase] This Digimon attacks" body (`ActiveAt::Granted`) — forces the
/// grantee to attack at the grantee-OWNER's Main-phase start.
fn granted_force_attack(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of the grantee owner's Main Phase]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ForceAttack {
        attacker: me,
        end_of_turn: false,
        suspend: true,
        digimon_only: false,
    }]))
}

/// link `[All Turns][OPT]` `When::WouldLeave` self-prevent: trash 1 link card → doesn't leave.
static WOULD_LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false;
        }
        // §15-7-2: the cost is payable only if this Digimon has ≥1 link card.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashLinks {
            host: CostPlacementHost::This,
            count: 1,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT21-073",
    name: "カリスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 超, cost 4. Form is a trait.
        DigivolveReq {
            traits: &["超"],
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MIND_CONTROL],
    attribute: Attribute::Social,
    form: Form::AppUltimate,
    // §8-4: "[Sociamon] & [Gossipmon]: Cost 0" — the 2 ordered link-card/source pairs.
    app_fusion: &[
        AppFusionReq {
            link_card: "ソーシャモン",
            from_name: "ゴシップモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ゴシップモン",
            from_name: "ソーシャモン",
            cost: 0,
        },
    ],
    link_dp: 4000,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 3,
        name_exact: None,
        in_text: None,
    }),
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may link 1 level 4 or lower Digimon card from your trash or this Digimon's digivolution cards to this Digimon without paying the cost.",
                "【登場時】【進化時】自分のトラッシュかこのデジモンの進化元から、Lv.4以下のデジモンカード1枚をこのデジモンにコストを支払わずにリンクできる。",
                "【登場時】【進化時】從我方廢卡區中或從此數碼寶貝的進化元中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線。",
                "【登场时】【进化时】可以从我方废弃区中或此数码宝贝的进化源中，不支付费用将1张等级不高于Lv.4的数码宝贝卡牌与此数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[3],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] This Digimon attacks.",
                "【自分のメインフェイズ開始時】このデジモンでアタックする。",
                "【我方主要階段開始時】使用此數碼寶貝進行攻擊。",
                "【我方的主要阶段开始时】用此数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, give 1 of your opponent's Digimon \"[Start of Your Main Phase] This Digimon attacks.\" until their turn ends.",
                "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，在對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[4],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area, by trashing 1 of this Digimon's link cards, it doesn't leave.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルエリアを離れるとき、このデジモンのリンクカード1枚を破棄することで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝即將離開戰鬥區時，廢除1張此數碼寶貝的連線卡片，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝将要离开战斗区时，可丢弃此数码宝贝的1张链接卡牌，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        // [0]/[1] `[On Play]`/`[When Digivolving]`: link 1 Lv≤4 Digimon from trash/dv-cards free.
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_le4_from_trash_free(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_le4_from_trash_free(ctx),
            },
        ),
        // [2] N7 `[Your Turn][Once Per Turn]` "when THIS gets linked → grant force-attack".
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_linked_grant_force_attack(ctx),
            },
        ),
        // [3] the GRANTED force-attack body (`ActiveAt::Granted`; referenced by `GrantEffect`).
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_force_attack(ctx),
            },
        ),
        // [4] link `[All Turns][OPT]` WouldLeave self-prevent (trash 1 link card).
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Link,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                stages: &WOULD_LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LINKCARD: CardDef = CardDef {
        number: "T-LK",
        name: "Linkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    fn bounce(ctx: &Ctx) -> RunResult {
        Ok(
            match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                Some(t) => crate::OutcomeData::Sequence(vec![crate::OpData::ReturnToHand {
                    iid: ctx.game.test_reference(t),
                }]),
                None => crate::OutcomeData::Nothing,
            },
        )
    }
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncer",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| bounce(ctx),
        })],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], links: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_links(links.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn bt21_link_dp_belongs_only_to_linked_host() {
        let reg = Registry::new(crate::cards::all_cards().to_vec());
        for (number, bonus) in [
            ("BT21-009", 2000),
            ("BT21-018", 3000),
            ("BT21-023", 4000),
            ("BT21-041", 2000),
            ("BT21-043", 3000),
            ("BT21-047", 2000),
            ("BT21-053", 2000),
            ("BT21-054", 2000),
            ("BT21-059", 3000),
            ("BT21-070", 3000),
            ("BT21-071", 3000),
            ("BT21-073", 4000),
            ("BT21-074", 4000),
        ] {
            let card = reg.get(number).unwrap();
            let mut g = Game::new();
            g.players[0].battle.push(inst(1, &[number], &[]));
            assert_eq!(
                crate::effective_dp(&g, &reg, 1),
                card.dp.test_value(),
                "{number}: top"
            );
            g.players[0].battle = vec![inst(1, &["BT1-010"], &[number])];
            assert_eq!(
                crate::effective_dp(&g, &reg, 1),
                2000 + bonus,
                "{number}: linked"
            );
            g.players[0].battle = vec![inst(1, &[number, "BT1-010"], &[])];
            assert_eq!(crate::effective_dp(&g, &reg, 1), 2000, "{number}: under");
        }
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.app_fusion.len(), 2);
        assert!(CARD.app_fusion.iter().all(|r| r.cost == 0));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert_eq!(CARD.link.as_ref().map(|l| l.cost), Some(3));
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
    }

    #[test]
    fn base_dp_does_not_include_link_bonus() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-073"], &[]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 8000);
    }

    #[test]
    fn linked_card_can_trash_itself_to_prevent_leaving() {
        let reg = Registry::new(vec![&CARD, &LINKCARD, &BOUNCER, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — the bounce is an effect leave
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-FOE"], &["BT21-073"]));
        g.players[1].battle.push(inst(20, &["T-FOE"], &[])); // §4-22 Red colour source
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Charismon did NOT leave (prevent paid)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .links()
                .is_empty(),
            "the link card was trashed"
        );
    }

    // A ＜Link＞-having Lv.3 Digimon (host req Lv.3+) — a valid link candidate for Charismon (Lv.5).
    static LK_TRASH: CardDef = CardDef {
        number: "T-LKT",
        name: "TrashLinkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        link: Some(LinkReq {
            min_level: Some(3),
            traits: &[],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static LINKER: CardDef = CardDef {
        number: "T-LKR",
        name: "Linkermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        link: Some(LinkReq {
            min_level: Some(3),
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };

    // effect[0] [On Play]: link a ≤Lv.4 ＜Link＞ Digimon from the TRASH to Charismon for free.
    #[test]
    fn on_play_links_le4_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &LK_TRASH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-073".into()];
        g.players[0].trash = vec!["T-LKT".into()]; // a ＜Link＞-having Lv.3 Digimon in the trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let charis = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT21-073"))
            .expect("Charismon on field");
        assert!(
            charis.links().iter().any(|l| l == "T-LKT"),
            "the trash Lv.3 ＜Link＞ card linked for free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-LKT"),
            "the linked card left the trash"
        );
        assert_eq!(
            c.memory, 0,
            "only the play cost 8 was paid (8 → 0); the link was free"
        );
    }

    // effect[1] [When Digivolving]: link a ≤Lv.4 ＜Link＞ Digimon from the TRASH to Charismon for free
    // (separate effect slot from [On Play]'s identical body).
    #[test]
    fn when_digivolving_links_le4_from_trash_free() {
        static SRC4: CardDef = CardDef {
            number: "T-S4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &LK_TRASH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"], &[]));
        g.players[0].hand = vec!["BT21-073".into()];
        g.players[0].deck = vec!["T-S4".into()]; // §8-1-3 digivolve draw
        g.players[0].trash = vec!["T-LKT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let charis = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            charis.links().iter().any(|l| l == "T-LKT"),
            "the trash Lv.3 ＜Link＞ card linked for free on digivolve"
        );
    }

    // effect[3] the GRANTED "[Start of Your Main Phase] This Digimon attacks" body, driven directly
    // via `Instance::installed` (BT12-107 idiom).
    #[test]
    fn granted_force_attack_fires_on_recipients_main() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Breeding; // advance lands on Main → fires StartOf(Main)
        g.turn_count = 3;
        let mut atk = inst(1, &["T-FOE"], &[]);
        atk.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT21-073".to_string(),
            effect_idx: 3,
            expires: crate::DurationData::UntilNextTurn,
        });
        g.players[1].battle.push(atk);
        // p0 (the user) has no security → the forced player-attack wins for p1.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.winner(),
            Some(1),
            "forced attack on a 0-security player wins for p1"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "attacker suspended"
        );
    }

    // effect[2] N7: a card linked ONTO Charismon (host) → install the granted force-attack on an opp.
    #[test]
    fn linked_host_grants_opponent_force_attack() {
        let reg = Registry::new(vec![&CARD, &LINKER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-073"], &[])); // Charismon host
        g.players[0].hand = vec!["T-LKR".into()];
        g.players[0].deck = vec!["T-LKR".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FOE"], &[])); // the opponent Digimon target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i
                    .installed()
                    .iter()
                    .any(|x| x.source == "BT21-073" && x.effect_idx == 3)),
            "the granted \"[Start Main] attacks\" body was installed on the opponent when Charismon got linked"
        );
    }
}

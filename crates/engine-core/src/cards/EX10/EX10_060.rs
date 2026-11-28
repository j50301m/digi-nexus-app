//! EX10-060 Lucemon: Satan Mode（ルーチェモン：サタンモード） — Digimon / Purple / Lv.7 / DP 16000 / play cost 16 / Mega /
//!   Virus / [Demon God].
//! Digivolve: Purple Lv.6: Cost 6.
//!   [Special Digivolution Condition] [Digivolve] [Lucemon: Chaos Mode]: Cost 6 (name-exact, §2-3-1-2).
//! [Effect]
//!   [On Play] [When Digivolving] By playing 1 [Lucemon: Larva] from your trash to your empty
//!     breeding area without paying the cost, delete all of your opponent's Digimon with the highest
//!     level.
//!   [When Digivolving] [When Attacking] [Once Per Turn] Your opponent may delete 1 of their Digimon
//!     or Tamers. If this effect didn't delete, trash their top security card and this Digimon
//!     unsuspends.
//! [Inherited] (none)   [Security] (none)
//! Q&A:
//!   Q5170 — the two [When Digivolving] boxes trigger simultaneously; the player chooses activation
//!     order.
//!   Q5171 — the [When Digivolving][When Attacking] box still COUNTS toward its [Once Per Turn] limit
//!     even when nothing happens (opponent doesn't delete AND no security to trash AND already
//!     unsuspended). Naturally satisfied: the pure-run activated ⇒ the OPT key bumps.
//!
//! Boxes (whole-card ownership):
//!
//! References: Q3788, §15-7, §15-7-4.

use crate::card_query::catalog::ex10_060 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_060::LARVA_GATE;
use crate::decision::prompt::catalog::ex10_060::LARVA_PICK;
use crate::decision::prompt::catalog::ex10_060::OPP_DELETE_PICK;

/// `[On Play]`/`[When Digivolving]` shared body: pay "play [Lucemon: Larva] from trash to empty
/// breeding for free", then delete all highest-level opponent Digimon.
static LARVA_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&LARVA_GATE),
    payment: CostPlan::One(CostPart::PlayOwnTrashToBreedingFree(CostTrashCard {
        accept: |d| d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d),
        prompt: &LARVA_PICK,
        auto_single: true,
    })),
    benefit: &EffectStage::Process(|ctx, _| {
        let mut ops: Vec<Op> = Vec::new();
        // "delete all of your opponent's Digimon with the highest level" (EX9-021 idiom).
        let opp_digimon = ctx.all_digimons(Filter::opponent_digimon());
        let highest = CardNumber::highest(opp_digimon.iter().map(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .map_or(CardNumber::ABSENT, |d| d.effective_level())
        }));
        let hl = highest;
        if hl.exists() {
            let mut batch_targets = Vec::new();
            for iid in &opp_digimon {
                if top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
                    == hl
                {
                    batch_targets.push(iid.clone());
                }
            }
            ops.extend(
                Simultaneous::Delete {
                    targets: batch_targets,
                }
                .into_ops(),
            );
        }
        Ok(ops_or_nothing(ops))
    }),
});

/// `[When Digivolving]`/`[When Attacking][Once Per Turn]` shared body (EX6-054 opponent-chooser).
fn opp_delete_else(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let opp = 1 - p;
    let opts: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect();
    let chosen = if opts.is_empty() {
        Vec::new()
    } else {
        ctx.pick_from_iids_for_prompt(opp, opts, 0, 1, &OPP_DELETE_PICK)?
    };
    // "If this effect didn't delete" (declined / no candidate / not actually deleted): trash the
    // opponent's top security + this Digimon unsuspends.
    delete_or_else(ctx, chosen.first().cloned(), move |_ctx| {
        Ok(Outcome::Sequence(vec![
            Op::TrashSecurityTop { player: opp, n: 1 },
            Op::Unsuspend { iid: me },
        ]))
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX10-060",
    name: "ルーチェモン：サタンモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(16),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Lucemon: Chaos Mode]: Cost 6 (name-exact).
        DigivolveReq {
            cost: 6,
            name_exact: Some("ルーチェモン：フォールダウンモード"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DEMON_GOD],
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
                "[On Play] [When Digivolving] By playing 1 [Lucemon: Larva] from your trash to your empty breeding area without paying the cost, delete all of your opponent's Digimon with the highest level.",
                "【登場時】【進化時】自分のトラッシュから、「ルーチェモン：ラルバ」1枚を空いている自分の育成エリアにコストを支払わずに登場させることで、最もLv.の高い相手のデジモン全てを消滅させる。",
                "【登場時】【進化時】從我方廢卡區中，1張「光明獸：幼蟲」不需耗費消耗值即可在我方育成區空位登場，並消滅對方全數Lv.最高的數碼寶貝。",
                "【登场时】【进化时】可从我方的废弃区中，不支付费用将1张“光明兽：幼虫”登场到我方空闲的养成区中，并消灭对方所有Lv.数值最高的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] Your opponent may delete 1 of their Digimon or Tamers. If this effect didn't delete, trash their top security card and this Digimon unsuspends.",
                "【進化時】【アタック時】[ターンに1回]相手は自身のデジモン/テイマー1体を消滅できる。この効果で消滅しなかったなら、相手のセキュリティを上から1枚破棄し、このデジモンをアクティブにする。",
                "【進化時】【攻擊時】［每回合1次］對方可以消滅自身1隻數碼寶貝/馴獸師。若以此效果沒有消滅，從對方安全區最上面廢除1張卡片、將此數碼寶貝置為活動狀態。",
                "【进化时】【攻击时】[每回合1次]对方可以消灭其1只数码宝贝/驯兽师。若通过此效果没有消灭，则丢弃对方安防区最上方的1张卡牌，并将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1, // [Once Per Turn]
            condition: None,
            run: |ctx| opp_delete_else(ctx),
        };
        &[
            Effect::staged(
                When::OnPlay,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &LARVA_STAGES,
                },
            ),
            Effect::staged(
                When::WhenDigivolving,
                StagedEffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    stages: &LARVA_STAGES,
                },
            ),
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CHAOS: CardDef = CardDef {
        number: "T-CHAOS",
        name: "ルーチェモン：フォールダウンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
        ..CardDef::EMPTY
    };
    static LARVA: CardDef = CardDef {
        number: "T-LARVA",
        name: "ルーチェモン：ラルバ",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static HI: CardDef = CardDef {
        number: "T-HI",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static LO: CardDef = CardDef {
        number: "T-LO",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn suspended_inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        let mut i = inst(iid, cards);
        i.suspended = true;
        i
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 16;
        g.next_iid = 60;
        g
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &CHAOS, &LARVA, &HI, &LO, &SEC])
    }

    // [On Play] box-a: [Lucemon: Larva] leaves the trash for the empty breeding area and every
    // highest-level opponent Digimon is deleted; the lower-level one survives.
    #[test]
    fn on_play_larva_to_breeding_and_deletes_highest() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 10;
        g.players[0].trash = vec!["T-LARVA".into()];
        g.players[0].hand = vec!["EX10-060".into()];
        g.players[0].deck = vec!["T-LO".into(); 3];
        g.players[1].deck = vec!["T-LO".into(); 3];
        g.players[1].battle.push(inst(10, &["T-HI"])); // Lv.6 = highest
        g.players[1].battle.push(inst(12, &["T-HI"])); // also Lv.6 — "all … with the highest level"
        g.players[1].battle.push(inst(11, &["T-LO"])); // Lv.4
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0])], // §15-7-4 activation gate
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .breeding
                .iter()
                .map(|i| i.stack().to_vec())
                .collect::<Vec<_>>(),
            vec![vec!["T-LARVA".to_string()]],
            "the cost put [Lucemon: Larva] into the empty breeding area"
        );
        assert!(c.players[0].trash.is_empty());
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![11],
            "both Lv.6 Digimon died; the Lv.4 one survived"
        );
    }

    // No [Lucemon: Larva] in the trash → the "by" cost is unpayable, so nothing is deleted either.
    #[test]
    fn on_play_skipped_without_larva() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX10-060".into()];
        g.players[0].deck = vec!["T-LO".into(); 3];
        g.players[1].deck = vec!["T-LO".into(); 3];
        g.players[1].battle.push(inst(10, &["T-HI"]));
        g.players[1].battle.push(inst(11, &["T-LO"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(c.players[0].breeding.is_empty());
        assert_eq!(c.players[1].battle.len(), 2, "no delete without the cost");
    }

    // §15-7-4: the "by playing [Lucemon: Larva]" cost is offered as a labeled gate, and declining
    // it leaves the Larva in the trash and deletes nothing.
    #[test]
    fn declining_the_larva_gate_pays_nothing() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 10;
        g.players[0].trash = vec!["T-LARVA".into()];
        g.players[0].hand = vec!["EX10-060".into()];
        g.players[0].deck = vec!["T-LO".into(); 3];
        g.players[1].deck = vec!["T-LO".into(); 3];
        g.players[1].battle.push(inst(10, &["T-HI"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&LARVA_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&LARVA_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the cost was offered as a labeled gate");
        let c = e.committed();
        assert!(c.players[0].breeding.is_empty(), "declined — no Larva");
        assert_eq!(
            c.players[0].trash,
            vec!["T-LARVA".to_string()],
            "declined — the Larva stayed in the trash"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "declined — nothing was deleted"
        );
    }

    /// Attack p1's suspended iid 20 with a board EX10-060 (iid 1), running `script` through the
    /// `[When Attacking][Once Per Turn]` box. p1 also holds iid 21 and two security cards.
    fn attack_with_satan_mode(script: &[Answer]) -> Game {
        let reg = reg();
        let mut g = base_game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-CHAOS", "EX10-060"]));
        g.players[1].battle.push(suspended_inst(20, &["T-LO"])); // the attack target
        g.players[1].battle.push(inst(21, &["T-LO"])); // the opponent's own delete option
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            },
            script,
        );
        e.committed().clone()
    }

    // [When Attacking][OPT]: the opponent declines, so "if this effect didn't delete" pays out —
    // their top security is trashed and Satan Mode stands back up.
    #[test]
    fn else_trashes_security_and_unsuspends() {
        // Declining a 0..=1 pick is the empty iid list, not a bool.
        let c = attack_with_satan_mode(&[Answer::Iids(vec![])]);
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the top security was trashed"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Satan Mode");
        assert!(
            !me.suspended,
            "declaring the attack suspended it; the effect unsuspended it again"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "nothing of the opponent's was deleted by the effect"
        );
    }

    // The opponent takes the delete instead → no security trash and no unsuspend.
    #[test]
    fn opponent_deletes_skips_else() {
        let c = attack_with_satan_mode(&[Answer::Iids(vec![21])]);
        assert_eq!(c.players[1].security.len(), 2, "security untouched");
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 21));
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Satan Mode");
        assert!(
            me.suspended,
            "it stayed suspended from declaring the attack"
        );
    }

    // (Q3788's family): the opponent chooses a Digimon that "isn't affected by your
    // opponent's effects" — it is not deleted, and "if this effect didn't delete" is read from the
    // applied report ⇒ their top security is trashed and Satan Mode unsuspends.
    #[test]
    fn opponent_choosing_an_effect_immune_digimon_still_pays_out() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMMLO",
            name: "Immunelowmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::OpponentAllEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CHAOS, &LARVA, &HI, &LO, &SEC, &IMMUNE]);
        let mut g = base_game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-CHAOS", "EX10-060"]));
        g.players[1].battle.push(suspended_inst(20, &["T-LO"])); // the attack target
        g.players[1].battle.push(inst(21, &["T-IMMLO"])); // the opponent's immune option
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            },
            &[Answer::Iids(vec![21])], // the opponent chooses their immune Digimon
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "chosen but not deleted"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "this effect didn't delete ⇒ the top security was trashed"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Satan Mode");
        assert!(!me.suspended, "…and Satan Mode unsuspended");
    }

    // [When Digivolving]: BOTH boxes trigger at once (Q5170), so §15-4-3 asks which resolves first.
    #[test]
    fn when_digivolving_runs_both_boxes() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-CHAOS"]));
        g.players[0].hand = vec!["EX10-060".into()];
        g.players[0].deck = vec!["T-LO".into(); 3]; // §8-1-3 digivolve draw
        g.players[0].trash = vec!["T-LARVA".into()];
        g.players[1].battle.push(inst(10, &["T-HI"])); // Lv.6 = highest → deleted by box-a
        g.players[1].battle.push(inst(11, &["T-LO"])); // Lv.4 → the survivor + box-b's option
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                // §15-4-3: `Number(options.len())` = resolve in the default queue order.
                Answer::Number(2),
                Answer::Indices(vec![0]), // box-a: §15-7-4 activation gate
                Answer::Iids(vec![]),     // box-b: the opponent declines their own delete
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .breeding
                .iter()
                .map(|i| i.stack().to_vec())
                .collect::<Vec<_>>(),
            vec![vec!["T-LARVA".to_string()]],
            "box-a paid its cost"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![11],
            "box-a deleted the highest-level opponent Digimon"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "box-b's else-branch trashed the top security"
        );
        assert_eq!(c.memory, 10 - 6);
    }
}

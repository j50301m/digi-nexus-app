//! BT17-049 Antylamon（アンティラモン） — Digimon / Green·Purple / Lv.5 / DP 8000 / play 8 / digivolve Green·Purple 4
//!   from Lv.4 / Ultimate / Virus / [Holy Beast].
//! Effect: [Special Digivolution Condition] [Digivolve] [Turuiemon]/[Wendigomon]: Cost 3
//!         ＜Alliance＞
//!         [When Digivolving] You may play 1 level 3 green or yellow Digimon card from your trash
//!           without paying the cost.
//! Inherited: [End of Attack] [Once Per Turn] By deleting 1 of your other suspended Digimon, you may
//!           play 1 level 3 Digimon card with the [Beast] trait from your trash without paying the
//!           cost.
//! Security: (none)
//! Q&A:
//!   Q2801 — you MAY use the inherited effect to delete one of your OWN level-3 [Beast] Digimon as
//!     the cost and then play that same deleted Digimon back from the trash without paying.
//!   Q2802 — if the deleted card had an [On Deletion] effect, that [On Deletion] does NOT activate
//!     once the card is removed from the trash (played) before the pending [On Deletion] resolves.
//!
//! References: Q2965, §15-7, §16-24, §8-1-2-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_049::EOA_DELETE_PICK;
use crate::decision::prompt::catalog::bt17_049::EOA_GATE;
use crate::decision::prompt::catalog::bt17_049::EOA_PLAY_PICK;
use crate::decision::prompt::catalog::bt17_049::PLAY_TRASH_GATE;

/// "level 3 green or yellow Digimon card".
fn lv3_green_or_yellow_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && (d.printed_colors().contains(&Color::Green)
            || d.printed_colors().contains(&Color::Yellow))
}

/// "level 3 Digimon card with the [Beast] trait".
fn lv3_beast_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && crate::card_query::catalog::bt17_049::TRAIT_EXACT_1.matches(&d)
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Trash],
        lv3_green_or_yellow_digimon,
        &PLAY_TRASH_GATE,
    )
}

/// inherited `[End of Attack][OPT]`: by deleting 1 of your OTHER suspended Digimon, you may play 1
/// Lv.3 [Beast] Digimon from your trash free.
static INHERITED_EOA_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&EOA_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        candidates: |ctx| {
            ctx.all_digimons(
                Filter::your_digimon()
                    .suspended(true)
                    .exclude(ctx.self_iid.clone()),
            )
        },
        prompt: &EOA_DELETE_PICK,
        read: None,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;

        let cands: Vec<(usize, CardId)> = ctx
            .game
            .trash(p)
            .iter()
            .enumerate()
            .filter(|(_, c)| ctx.registry.get(c).is_some_and(lv3_beast_digimon))
            .map(|(i, c)| (i, c.clone()))
            .collect();
        if cands.is_empty() {
            return Ok(Outcome::Nothing); // the cost was paid; no play available
        }
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        // "you may" — mass single pick, label only (0 = decline).
        let pick = ctx.for_play(
            p,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, 0, 1, &EOA_PLAY_PICK),
        )?;
        let Some((index, _)) = pick.first().and_then(|&j| cands.get(j)).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT17-049",
    name: "アンティラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Turuiemon]/[Wendigomon]: Cost 3 (name OR).
        DigivolveReq {
            cost: 3,
            name_exact: Some("トゥルイエモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 3,
            name_exact: Some("ウェンディモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    properties: &[Property::Alliance],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 level 3 green or yellow Digimon card from your trash without paying the cost.",
                "【進化時】自分のトラッシュから、緑/黄のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方廢卡區中，1張綠色/黃色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的废弃区中，不支付费用登场1张Lv.3的绿色/黄色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] By deleting 1 of your other suspended Digimon, you may play 1 level 3 Digimon card with the [Beast] trait from your trash without paying the cost.",
                "【アタック終了時】[ターンに1回]レスト状態の他の自分のデジモン1体を消滅させることで、自分のトラッシュから、特徴に「獣型」を持つLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊結束時】［每回合1次］消滅我方1隻其他休息狀態的數碼寶貝，從我方廢卡區中，1張擁有「獸型」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击结束时】[每回合1次]可消灭我方另1只休息状态的数码宝贝，并可以从我方的废弃区中，不支付费用登场1张拥有“兽型”特征的Lv.3数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                stages: &INHERITED_EOA_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TURUIEMON: CardDef = CardDef {
        number: "T-TUR",
        name: "トゥルイエモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GREEN_LV3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn alliance_printed_and_special_lines() {
        assert!(CARD.properties.contains(&Property::Alliance));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("トゥルイエモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ウェンディモン") && r.cost == 3)
        );
    }

    // [When Digivolving]: play a Lv.3 green Digimon from trash free.
    #[test]
    fn digivolving_plays_lv3_green_from_trash() {
        let reg = Registry::new(vec![&CARD, &TURUIEMON, &GREEN_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TUR"], false)); // the [Turuiemon] source (cost-3 line)
        g.players[0].hand = vec!["BT17-049".into()];
        g.players[0].trash = vec!["T-G3".into()];
        g.players[0].deck = vec!["T-TUR".into(); 2]; // §8-1-3 draw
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
                // [Turuiemon] source matches BOTH the cost-4 green line and the cost-3 special
                // line → ChooseMode over sorted-distinct costs [3, 4]; index 0 = the cost-3 line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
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
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-G3")),
            "played the Lv.3 green Digimon from trash for free"
        );
    }

    // inherited [End of Attack][OPT]: delete an OWN other suspended Digimon → play a Lv.3 [Beast] from trash.
    // §15-7-2: the cost victim can't be deleted by effects ⇒ the "by deleting" cost was
    // not executed ⇒ NO Lv.3 [Beast] is played from the trash. (＜Evade＞ is no use here: the cost
    // candidates must be SUSPENDED, and a suspended Digimon has no evade to pay with.)
    #[test]
    fn an_undeletable_victim_withholds_the_beast_play() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &GREEN_LV3, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT17-049", "T-CAR"], false));
        let mut victim = inst(2, &["T-FOE"], true); // suspended (a legal cost candidate)
        victim.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(victim);
        g.players[0].trash = vec!["T-G3".into()];
        g.players[1].security = vec![SecCard::down("T-FOE".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => {
                    panic!("no play pick may be asked when the cost went unpaid")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 25, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the cost victim could not be deleted (still on the field)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-G3"),
            "§15-7-2: the cost was not executed ⇒ the Lv.3 [Beast] stays in the trash"
        );
    }

    #[test]
    fn inherited_eoa_deletes_suspended_plays_beast() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &GREEN_LV3, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        // Antylamon buried under an 11000 carrier (inherited box live); it attacks the player.
        g.players[0]
            .battle
            .push(inst(1, &["BT17-049", "T-CAR"], false));
        // An OTHER suspended own Digimon (the cost victim).
        g.players[0].battle.push(inst(2, &["T-FOE"], true));
        g.players[0].trash = vec!["T-G3".into()]; // a Lv.3 [Beast] to play
        g.players[1].security = vec![SecCard::down("T-FOE".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // the cost victim
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play the Beast
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other suspended Digimon was deleted (cost)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-G3")),
            "played the Lv.3 [Beast] from trash for free"
        );
    }
}

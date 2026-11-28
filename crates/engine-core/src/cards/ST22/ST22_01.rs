//! ST22-01 Viximon（ポコモン） — Yellow Digi-Egg, Lv.2, In-Training, [Lesser], rarity C.
//! Digivolve: (none — a Digi-Egg).
//! Effect: (none)
//! Inherited: [Your Turn] [Once Per Turn] When you use Option cards with the [Onmyōjutsu] or
//!            [Plug-In] trait, this Digimon may digivolve into a Digimon card with [Kyubimon],
//!            [Taomon] or [Sakuyamon] in its name in the hand with the digivolution cost
//!            reduced by 3.
//! Security: (none)
//! JA inherited: 【自分のターン】[ターンに1回]自分が特徴に「陰陽術」/「プラグイン」を持つオプション
//!               カードを使用したとき、このデジモンを手札の名称に「キュウビモン」/「タオモン」/
//!               「サクヤモン」を含むデジモンカードに支払う進化コスト-3で進化できる。
//!
//! - "may" → labeled yes/no gate first, then the mandatory labeled pick (ST17-09 pattern);
//!   no candidate ⇒ the whole box skips silently (and the OPT is not spent — only a run that
//!   produces ops marks §15-14-1).
//!
//! References: §1-3-9, §2-3-1-2, §2-3-1-3, §4-22, §9-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st22_01::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::st22_01::DIGIVOLVE_PICK;

/// §2-3-1-3 "in its name" — contains, alias-aware (ACE / Maid Mode qualify).
fn named_digivolve_target(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && [
            &crate::card_query::catalog::st22_01::NAME_CONTAINS_1,
            &crate::card_query::catalog::st22_01::NAME_CONTAINS_2,
            &crate::card_query::catalog::st22_01::NAME_CONTAINS_3,
        ]
        .iter()
        .any(|n| n.matches(&d))
}

// Inherited [Your Turn] [Once Per Turn]: when you use an [Onmyōjutsu]/[Plug-In] Option, this
// Digimon may digivolve into a [Kyubimon]/[Taomon]/[Sakuyamon]-named hand card at cost −3.
fn inherited_option_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "When YOU use Option cards with the [Onmyōjutsu] or [Plug-In] trait" — scope the
    // broadcast by the user and the used card's rule-trait view.
    let Event::OptionUsed { player, card, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if !ctx.registry.get(card).is_some_and(|d| {
        onmyojutsu_or_plug_in(
            &d,
            &crate::card_query::catalog::st22_01::TRAIT_EXACT_1,
            &crate::card_query::catalog::st22_01::TRAIT_EXACT_2,
        )
    }) {
        return Ok(Outcome::Nothing);
    }
    // Use the executor's requirement query; the discount does not waive eligibility.
    let cands = ctx.blast_digivolve_candidates(&host, CardZone::Hand, &named_digivolve_target);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let Some(&pick) = ctx
            .pick_from_cards_prompt(
                cands
                    .iter()
                    .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                    .collect(),
                1,
                1,
                &DIGIVOLVE_PICK,
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(into) = cands.get(pick).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: host,
            hand_index: into,
            payment: Payment::PrintedCost { discount: 3 },
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "ST22-01",
    name: "ポコモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Yellow],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When you use Option cards with the [Onmyōjutsu] or [Plug-In] trait, this Digimon may digivolve into a Digimon card with [Kyubimon], [Taomon] or [Sakuyamon] in its name in the hand with the digivolution cost reduced by 3.",
            "【自分のターン】[ターンに1回]自分が特徴に「陰陽術」/「プラグイン」を持つオプションカードを使用したとき、このデジモンを手札の名称に「キュウビモン」/「タオモン」/「サクヤモン」を含むデジモンカードに支払う進化コスト-3で進化できる。",
            "【我方回合】［每回合1次］我方使用擁有「陰陽術」/「外掛程式」特徵的行動卡時，此數碼寶貝可以耗費進化消耗值-3進化成手牌中名稱包含「九尾狐獸」/「祭師獸」/「沙古牙獸」的數碼寶貝卡。",
            "【我方的回合】[每回合1次]当我方使用拥有“阴阳术”/“插件”特征的选项卡牌时，可以将此数码宝贝以需支付的进化费用-3进化成手牌中的名称中包含“九尾兽”/“道士兽”/“咲耶兽”的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenOptionUsed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_option_digivolve(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The yellow Lv.3 carrier top — the digivolve lines below accept it.
    static Y3: CardDef = CardDef {
        number: "T-Y3",
        name: "Y3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Kyubimon]-named Lv.4 with line "yellow Lv.3: cost 5" — pays 5−3 = 2.
    static KYU5: CardDef = CardDef {
        number: "T-KYU5",
        name: "Moonキュウビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 5,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // A [Taomon]-named Lv.4 with line cost 2 — the §1-3-9 floor: pays max(2−3, 0) = 0.
    static TAO2: CardDef = CardDef {
        number: "T-TAO2",
        name: "タオモン Jr.",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // A [Sakuyamon]-named Lv.5 whose line accepts a Lv.4 — the would-be SECOND digivolve.
    static SAKU6: CardDef = CardDef {
        number: "T-SAKU6",
        name: "サクヤモン Maid",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 6,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // A [Plug-In] Option (use cost 1, [Main] does nothing) — the trigger source.
    static PLUG_OPT: CardDef = CardDef {
        number: "T-POPT",
        name: "Plug Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        traits: &[crate::TypeTrait::PLUG_IN],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };
    // An Option WITHOUT the traits — must never trigger the box.
    static PLAIN_OPT: CardDef = CardDef {
        number: "T-VOPT",
        name: "Plain Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &Y3, &KYU5, &TAO2, &SAKU6, &PLUG_OPT, &PLAIN_OPT, &FILLER,
        ])
    }

    fn game(hand: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        // The Viximon-inherited carrier: a yellow Lv.3 top over ST22-01.
        g.players[0].battle = vec![inst(1, &["ST22-01", "T-Y3"])];
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g
    }

    #[test]
    fn option_use_offers_real_sakuyamon_x_conditional_line() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_ex2_024::CARD,
            &crate::cards::card_ex8_037::CARD,
            &PLUG_OPT,
            &FILLER,
        ]);
        let mut g = game(&["T-POPT", "EX8-037"]);
        g.players[0].battle = vec![inst(1, &["ST22-01", "EX2-024"])];
        let mut e = Engine::new(g, &reg);

        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision,
            "Lv.6 Sakuyamon qualifies through the conditional line, not the yellow Lv.5 line"
        );
        if let DecisionKind::ChoosePendingEffect { options } =
            e.decision().unwrap().kind.selection_kind()
        {
            let answer = Answer::Number(options.len() as i32);
            assert_eq!(e.answer_choice(answer), StepResult::AwaitDecision);
        }
        match e
            .decision()
            .expect("conditional evolution offer")
            .kind
            .selection_kind()
        {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(options, &vec!["EX8-037".to_string()]);
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["ST22-01", "EX2-024", "EX8-037"]
        );
        assert_eq!(c.memory, 4, "option 1; conditional evolution max(1 - 3, 0)");
        assert_eq!(c.players[0].deck.len(), 1, "evolution draws once");
    }

    #[test]
    fn option_use_does_not_offer_conditional_line_when_evolution_is_forbidden() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_ex2_024::CARD,
            &crate::cards::card_ex8_037::CARD,
            &PLUG_OPT,
            &FILLER,
        ]);
        let mut g = game(&["T-POPT", "EX8-037"]);
        let mut host = inst(1, &["ST22-01", "EX2-024"]);
        host.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Digivolve),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle = vec![host];
        let mut e = Engine::new(g, &reg);

        let mut result = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while result == StepResult::AwaitDecision {
            let DecisionKind::ChoosePendingEffect { options } =
                e.decision().unwrap().kind.selection_kind()
            else {
                panic!("a restricted source must not offer an evolution choice");
            };
            result = e.answer_choice(Answer::Number(options.len() as i32));
        }
        assert_eq!(result, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["ST22-01", "EX2-024"]);
        assert_eq!(c.memory, 4);
        assert_eq!(c.players[0].deck.len(), 2, "no evolution draw");
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == "EX8-037")
        );
    }

    // Using a [Plug-In] Option offers the gated digivolve; the cost paid is the printed
    // line (5) − 3 = 2, NOT 0 and NOT 5 (revert the discount → the memory assertion fails).
    #[test]
    fn option_use_offers_digivolve_and_pays_printed_minus_three() {
        let reg = registry();
        let g = game(&["T-POPT", "T-KYU5"]);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        // Gate first (labeled), then the mandatory pick (labeled) — order.
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone())),
            Some(DIGIVOLVE_GATE.text().clone())
        );
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(options, &vec!["T-KYU5".to_string()]);
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["ST22-01", "T-Y3", "T-KYU5"],
            "digivolved onto the carrier"
        );
        assert_eq!(c.memory, 2, "5 − option 1 − (line 5 − 3) = 2");
        assert_eq!(c.players[0].deck.len(), 1, "§8-1-3 digivolve draw");
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL".to_string()],
            "the option and the digivolve card left the hand; the §8-1-3 draw arrived"
        );
    }

    // §1-3-9 floor: a printed line of 2 with the −3 reduction pays 0.
    #[test]
    fn discount_floors_at_zero() {
        let reg = registry();
        let g = game(&["T-POPT", "T-TAO2"]);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-TAO2")
        );
        assert_eq!(c.memory, 4, "5 − option 1 − max(2 − 3, 0) = 4");
    }

    // An Option WITHOUT the [Onmyōjutsu]/[Plug-In] trait never triggers the box.
    #[test]
    fn non_trait_option_does_not_trigger() {
        let reg = registry();
        let g = game(&["T-VOPT", "T-KYU5"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle,
            "no gate, no pick"
        );
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack().len(), 2, "no digivolve");
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-KYU5".to_string())
        );
        assert_eq!(c.memory, 4, "only the option's use cost was paid");
    }

    // [Once Per Turn]: after the first activation the second qualifying use that turn offers
    // nothing — even though a hand card (T-SAKU6) now accepts the new Lv.4 top.
    #[test]
    fn once_per_turn_blocks_a_second_use() {
        let reg = registry();
        let g = game(&["T-POPT", "T-POPT", "T-KYU5", "T-SAKU6"]);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack()
                .last()
                .map(String::as_str),
            Some("T-KYU5"),
            "the first use digivolved"
        );
        // Second [Plug-In] Option in the SAME turn: the OPT is spent — no decision at all.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle,
            "[Once Per Turn] already used"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-KYU5"),
            "no second digivolve"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SAKU6".to_string())
        );
    }
}

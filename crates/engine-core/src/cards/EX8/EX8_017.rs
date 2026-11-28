//! EX8-017 Crabmon（ガニモン） — Digimon / Blue / Lv.3 / DP 1000 / play cost 3 / Rookie / Data / [Crustacean]/[DS].
//! Digivolve: Blue Lv.2: Cost 0.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[DS] trait: Cost 0.
//! [Effect]
//!   [On Play] 1 of your Digimon gains ＜Blocker＞ until the end of your opponent's turn.
//! [Inherited]
//!   ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_017::BLOCKER_PICK;

/// `[On Play]`: 1 of your Digimon gains ＜Blocker＞ until the end of your opponent's turn (mandatory).
fn on_play_grant_blocker(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::your_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    match ctx
        .pick_from_iids_prompt(cands, 1, 1, &BLOCKER_PICK)?
        .first()
    {
        Some(target) => Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Blocker,
            duration: until_their_turn_end(ctx),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX8-017",
    name: "ガニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[DS] trait: Cost 0 (trait-scoped, no colour gate).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["DS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CRUSTACEAN, crate::TypeTrait::DS],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] 1 of your Digimon gains ＜Blocker＞ until the end of your opponent's turn.",
            "【登場時】相手のターン終了まで、自分のデジモン1体は≪ブロッカー≫を得る。",
            "【登場時】在對方回合結束前，我方1隻數碼寶貝獲得《格擋》。",
            "【登场时】直到对方的回合结束为止，我方的1只数码宝贝获得《阻挡者》效果。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_grant_blocker(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow Lv.2 [DS] — satisfies ONLY the trait special line (not the blue colour line).
    static DS2: CardDef = CardDef {
        number: "T-DS2",
        name: "Dsbabymon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A blue Lv.2 with NO [DS] — satisfies the colour line only.
    static BLUE2: CardDef = CardDef {
        number: "T-B2",
        name: "Bluebabymon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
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

    // [On Play]: the chosen own Digimon gains ＜Blocker＞ until the opponent's turn ends.
    #[test]
    fn on_play_grants_blocker_to_chosen() {
        let reg = Registry::new(vec![&CARD, &HOST, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // an existing own Digimon target
        g.players[0].hand = vec!["EX8-017".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Blocker),
            "the chosen Digimon gained ＜Blocker＞"
        );
        // The buff carries the "until the opponent's turn ends" (UntilNextTurn) duration.
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i
                    .buffs()
                    .iter()
                    .any(|b| matches!(b.duration, crate::DurationData::UntilNextTurn))),
            "granted until the end of the opponent's turn"
        );
    }

    // The [Special Digivolution Condition] trait line: a YELLOW Lv.2 [DS] digivolves in for cost 0
    // (the blue colour line does NOT accept it).
    #[test]
    fn digivolves_via_ds_trait_line_for_zero() {
        let reg = Registry::new(vec![&CARD, &DS2, &BLUE2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-DS2"])];
        g.players[0].hand = vec!["EX8-017".into()];
        g.players[0].deck = vec!["T-DS2".into(); 2];
        let mut e = Engine::new(g, &reg);
        // One satisfied line at cost 0 → forced (no [On Play]; digivolving ≠ playing), but the §8-1-3
        // rule-draw fires.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 20);
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-DS2", "EX8-017"]);
        assert_eq!(c.memory, 5, "the trait line costs 0");
    }

    // Inherited ＜Jamming＞ grants to a host on all turns (buried under a Lv.4).
    #[test]
    fn inherited_jamming_grants_to_host() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — [All Turns] grant
        g.players[0].battle.push(inst(1, &["EX8-017", "T-HOST"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "the host gains inherited ＜Jamming＞ on all turns"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Jamming);
    }
}

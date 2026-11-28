//! BT22-008 Agumon（アグモン） — Digimon / Red / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine / [Reptile]/[CS].
//! Digivolve: Red/Blue Lv.2: Cost 0 (§4-24 two single-colour OR lines, NEVER `colors:&[Red,Blue]`).
//! [Special Digivolution Condition] [Digivolve] [Koromon]/Lv.2 w/[CS] trait: Cost 0.
//! [Effect]
//!   [On Play] You may return 1 Digimon card with [Greymon], [Garurumon] or [Omnimon] in its name
//!     from your trash to the hand.
//! [Inherited]
//!   [End of Your Turn] This Digimon and any of your other Digimon may DNA digivolve into a Digimon
//!     card in the hand.
//! [Security] (none)
//!
//! - digivolve: the printed "Red/Blue Lv.2 cost 0" requirement = TWO single-colour OR lines (§4-24).
//!   The `[Special Digivolution Condition]` "[Koromon]/Lv.2 w/[CS] trait" = a name-exact [Koromon]
//!   line (colour/level-agnostic bare-bracket) PLUS a colourless `level: 2` `traits: ["CS"]` line,
//!   both cost 0.
//! - effect[0] `[On Play]`: "you may return 1 [Greymon]/[Garurumon]/[Omnimon]-name Digimon from trash
//!   to hand" — a labeled yes/no gate, then a pick, `Op::MoveToHand { zone: Trash }`
//!   (skipped whole when no candidate).
//! - inherited `[End of Your Turn]` granted DNA digivolution → the shared `common::end_of_turn_granted_dna`
//!   helper (ST9-08/ST10-02/ST10-04 idiom): "this Digimon and one of your OTHER Digimon may DNA
//!   digivolve into a DNA-capable hand card"; the engine re-validates the pair via `dna_cost`.

use crate::card_query::catalog::bt22_008 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_008::RETURN_GATE;
use crate::decision::prompt::catalog::bt22_008::RETURN_PICK;

/// "a Digimon card with [Greymon], [Garurumon] or [Omnimon] in its name" (alias-aware).
fn greymon_garurumon_omnimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_CONTAINS_GREYMON.matches(&d)
            || query::NAME_CONTAINS_GARURUMON.matches(&d)
            || query::NAME_CONTAINS_OMNIMON.matches(&d))
}

fn on_play_return(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let matching: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(greymon_garurumon_omnimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // "you may" — labeled gate first; no candidate ⇒ skip the whole thing.
    if matching.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let opts: Vec<CardId> = matching.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(index, _)) = matching.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![index],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-008",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed "Red/Blue Lv.2 cost 0" = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Koromon]: Cost 0 (bare-bracket name-exact).
        DigivolveReq {
            cost: 0,
            name_exact: Some("コロモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[CS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] This Digimon and any of your other Digimon may DNA digivolve into a Digimon card in the hand.",
                "【自分のターン終了時】このデジモンと他の自分のデジモンで、手札のデジモンカードにジョグレス進化できる。",
                "【我方回合結束時】使用此數碼寶貝和我方其他數碼寶貝，可以合體進化成手牌中的數碼寶貝卡。",
                "【我方的回合结束时】可以将此数码宝贝和我方的其它数码宝贝合步进化成手牌中的数码宝贝卡牌。",
            ),
        },
        EffectText {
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
                "[On Play] You may return 1 Digimon card with [Greymon], [Garurumon] or [Omnimon] in its name from your trash to the hand.",
                "【登場時】自分のトラッシュから、名称に「グレイモン」/「ガルルモン」/「オメガモン」を含むデジモンカード1枚を手札に戻せる。",
                "【登場時】從我方廢卡區中，可將1張名稱包含「暴龍獸」/「加魯魯獸」/「奧米加獸」的數碼寶貝卡放回手牌。",
                "【登场时】可以从我方的废弃区中，将1张名称中包含“暴龙兽”/“加鲁鲁兽”/“奥米加兽”的数码宝贝卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_return(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| common::end_of_turn_granted_dna(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines_present() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("コロモン") && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.level == Some(2))
        );
    }

    // [On Play]: return a [Greymon]-name Digimon from the trash to the hand (gated yes → pick).
    #[test]
    fn on_play_returns_greymon_from_trash() {
        let reg = Registry::new(vec![&CARD, &GREYMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT22-008".into()];
        g.players[0].trash = vec!["T-GREY".into()];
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
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GREY"),
            "the [Greymon] returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-GREY"),
            "it left the trash"
        );
    }

    // Inherited [End of Your Turn]: this Digimon and another friendly Digimon may DNA
    // digivolve into a DNA-capable hand card (`common::end_of_turn_granted_dna`, box index 1).
    static PARTNER: CardDef = CardDef {
        number: "T-PART",
        name: "Partnermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The top of the host's stack — its printed stats (Red Lv.3) are what the DNA req reads
    // (the CURRENT top identity, not the buried Agumon), while Agumon underneath keeps the
    // inherited box active (`ActiveAt::Inherited` only fires while NOT top of its own stack).
    static HOST_TOP: CardDef = CardDef {
        number: "T-HTOP",
        name: "HostTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DNA_TARGET: CardDef = CardDef {
        number: "T-DNA",
        name: "Dnamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(3),
            },
            right: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    #[test]
    fn end_of_turn_offers_a_dna_digivolve() {
        let reg = Registry::new(vec![&CARD, &PARTNER, &HOST_TOP, &DNA_TARGET, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0; // §6-6-4: turn end is postponed (stays p0) so we can observe the result
        g.next_iid = 100;
        // Agumon buried under a Red Lv.3 top card — inherited box active, top identity matches
        // the DNA req's left slot (Red Lv.3).
        g.players[0].battle.push(inst(1, &["BT22-008", "T-HTOP"]));
        g.players[0].battle.push(inst(2, &["T-PART"])); // the other friendly Digimon (Blue Lv.4)
        g.players[0].hand = vec!["T-DNA".into()]; // DNA-capable target
        g.players[0].deck = vec!["T-FILL".into()]; // §8-2-3 draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);

        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1, 2])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DNA"))
            .expect("DNA-digivolved Dnamon on the field");
        assert!(dna.stack().iter().any(|c| c == "BT22-008"));
        assert!(dna.stack().iter().any(|c| c == "T-PART"));
        assert!(!c.players[0].hand.iter().any(|x| x == "T-DNA"));
    }

    // No [Greymon]/[Garurumon]/[Omnimon] in trash → the [On Play] gate is skipped (no-op).
    #[test]
    fn on_play_noop_without_candidate() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT22-008".into()];
        g.players[0].trash = vec!["T-PL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0].trash.iter().any(|x| x == "T-PL"),
            "the plain card stayed in trash"
        );
    }
}

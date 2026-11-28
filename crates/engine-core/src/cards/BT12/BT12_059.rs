//! BT12-059 Agumon（アグモン） — Black/Red Digimon, Lv.3, DP 2000, play cost 3, Rookie, Vaccine, [Reptile].
//! Digivolve: Black Lv.2: Cost 1.
//! [Effect] [Special Digivolution Condition] [Digivolve] 0 from [Koromon]
//!          [On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with [Greymon] or
//!            [Omnimon] in its name and 1 Tamer card with [Tai Kamiya] in its name among them to your
//!            hand. Place the rest at the bottom of your deck in any order.
//! [Inherited] [All Turns] While this Digimon has [Greymon] or [Omnimon] in its name, it gets +1000 DP.
//! [Security] (none)
//!
//! Q&A references: Q2187, Q2188.

use crate::card_query::catalog::bt12_059 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt12_059::GROUP_GREYMON_OMNIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt12_059::GROUP_TAI_KAMIYA;

use crate::decision::prompt::catalog::bt12_059::ADD_PICK;

/// "Digimon card with [Greymon] OR [Omnimon] in its name."
fn greymon_or_omnimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card()
        && (d.matches_name(&query::NAME_CONTAINS_GREYMON)
            || d.matches_name(&query::NAME_CONTAINS_OMNIMON))
}
/// "Tamer card with [Tai Kamiya] in its name."
fn tai_tamer(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.matches_name(&query::NAME_CONTAINS_3)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let digi_eligible: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, greymon_or_omnimon);
            let tamer_eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, tai_tamer);
            let mut groups: Vec<RevealGroup> = Vec::new();
            // Q2188: a present category MUST be added (min 1); an absent one is skipped.
            if !digi_eligible.is_empty() {
                groups.push(RevealGroup {
                    label: GroupLabel::Text(GROUP_GREYMON_OMNIMON.clone()),
                    eligible: digi_eligible,
                    min: 1,
                    max: 1,
                });
            }
            if !tamer_eligible.is_empty() {
                groups.push(RevealGroup {
                    label: GroupLabel::Text(GROUP_TAI_KAMIYA.clone()),
                    eligible: tamer_eligible,
                    min: 1,
                    max: 1,
                });
            }
            let to_hand_offsets = if groups.is_empty() {
                Vec::new()
            } else {
                ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &ADD_PICK)?
            };
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

fn inherited_greymon_omnimon_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        d.matches_name(&query::NAME_CONTAINS_GREYMON)
            || d.matches_name(&query::NAME_CONTAINS_OMNIMON)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT12-059",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Koromon] — bare-bracket name line.
        DigivolveReq {
            name_exact: Some("コロモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE],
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
            "[On Play] Reveal the top 4 cards of your deck. Add 1 Digimon card with [Greymon] or [Omnimon] in its name and 1 Tamer card with [Tai Kamiya] in its name among them to your hand. Place the rest at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の名称に「グレイモン」か「オメガモン」を含むデジモンカードと名称に「八神太一」を含むテイマーカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中名稱包含「暴龍獸」或「奧米加獸」的數碼寶貝卡和名稱包含「八神太一」的馴獸師卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张名称中包含“暴龙兽”或“奥米加兽”的数码宝贝卡牌和1张名称中包含“八神太一”的驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_greymon_omnimon_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static GREYMON: CardDef = CardDef {
        number: "T-GR",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAI: CardDef = CardDef {
        number: "T-TAI",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn koromon_digivolve_line_present() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert_eq!(CARD.digivolve[1].name_exact, Some("コロモン"));
        assert_eq!(CARD.digivolve[1].cost, 0);
    }

    // [On Play]: reveal 4 holding a Greymon + Tai → must add BOTH (Q2188).
    #[test]
    fn reveal_adds_both_categories() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &TAI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-059".into()];
        // Deck top (tail) → Greymon, Tai, Filler, Filler.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-TAI".into(),
            "T-GR".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // Two RevealGroups (pick_grouped → ChooseGrouped): the Greymon (offset 0) and the
                // Tai (offset 1).
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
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
                .hand
                .iter()
                .any(|card| card.number() == &"T-GR".to_string()),
            "Greymon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-TAI".to_string()),
            "Tai added"
        );
    }

    // inherited [All Turns]: a [Greymon]-name carrier gets +1000 DP.
    #[test]
    fn inherited_plus_1000_while_greymon_name() {
        let reg = Registry::new(vec![&CARD, &GREYMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        // A Greymon top over a buried Agumon (inherited box live).
        g.players[0].battle.push(inst(1, &["BT12-059", "T-GR"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "5000 base + 1000 from the inherited [Greymon]-name buff"
        );
    }
}

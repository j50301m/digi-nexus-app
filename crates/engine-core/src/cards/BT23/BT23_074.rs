//! BT23-074 Eater Legion（イーター・レギオン） — Digimon / White / (no level) / DP 8000 / play 8 / Eater / [Hudie]/[CS].
//! [Special Digivolution Condition]
//!   [Digivolve] [Erika Mishima]: Cost 3
//! [Effect]
//!   ＜Alliance＞ ＜Reboot＞
//!   [On Play] [When Digivolving] If you have [Mother Eater] in the breeding area, you may play up
//!     to 6 play cost's total worth of Digimon cards with the [Eater] trait from your hand without
//!     paying the costs.
//! [Inherited] (none) / [Security] (none)
//! Q&A: Q5351 — digivolving from a Tamer played this turn still can't attack that turn. Q6703 — a
//!   Tamer-source digivolve does not treat the Tamer as a Digimon; board "when digivolving"
//!   observers don't fire (the F2 suppression), and a "Digimon can't digivolve" lock does NOT bar
//!   this Tamer-source line. Q6704 — the digivolution bonus draw still happens. Q6705 — the Tamer
//!   under the Digimon is a digivolution card; Q6706 — its [Security] text is NOT gained;
//!   Q6707 — its inherited effects ARE gained. (All engine-side, F2/.)
//!
//! - digivolve: `DigivolveReq { name_exact: "御島エリカ", cost: 3 }` — the Tamer-source special
//!   line (the BT22-081 [Yuuko Kamishiro] precedent; matched against the source's TOP card).
//! - Eater form → `[Eater]` declared as a real trait (BT22-079 convention).
//! - `[On Play]`/`[When Digivolving]` (same body): gated on a breeding-area [Mother Eater] (top
//!   name, alias-aware). "up to 6 play cost's total worth … from your hand" is a HAND-card
//!   subset-sum — no engine hand-sum pick exists (the sum-capped picks are field-iid based), so the
//!   BT20-098 idiom applies: pick ONE AT A TIME (each pick optional, 0..=1) offering only hand
//!   [Eater] Digimon cards whose PRINTED play cost fits the remaining budget; stop on an empty pick
//!   or an exhausted budget. The collected picks are emitted as `Op::PlayCardFromZone { free }` in
//!   DESCENDING hand-index order so earlier plays never shift a later index (the BT20-098 stale-
//!   index lesson).

use crate::card_query::catalog::bt23_074 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_074::PLAY_PICK;

/// An [Eater]-trait Digimon card (the free-play pool).
fn eater_digimon_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt23_074::TRAIT_EXACT_1.matches(&d)
}

/// Whether you have a [Mother Eater] in the breeding area (top card, alias-aware).
fn has_breeding_mother_eater(ctx: &Ctx) -> bool {
    ctx.game.breeding(ctx.controller).any(|i| {
        field_top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
    })
}

/// `[On Play]`/`[When Digivolving]`: with a breeding [Mother Eater], play up to 6 play cost's total
/// worth of hand [Eater] Digimon cards for free (one-at-a-time running-sum picks, BT20-098 idiom).
fn play_eaters_up_to_six(ctx: &Ctx) -> RunResult {
    if !has_breeding_mother_eater(ctx) {
        return Ok(Outcome::Nothing);
    }
    let mut remaining = CardNumber::new(6);
    let mut chosen: Vec<usize> = Vec::new(); // hand indices, in pick order
    loop {
        let cands: Vec<usize> =
            ctx.game
                .own_hand()
                .iter()
                .enumerate()
                .filter(|(i, c)| {
                    !chosen.contains(i)
                        && ctx.registry.get(c).is_some_and(|d| {
                            eater_digimon_card(d) && d.is_play_cost_at_most(remaining)
                        })
                })
                .map(|(i, _)| i)
                .collect();
        if cands.is_empty() {
            break; // budget exhausted / no affordable [Eater] left
        }
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        // "up to" — every pick is optional (0..=1); an empty pick stops the run.
        let picked = ctx.for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
        )?;
        let Some(&pos) = picked.first() else {
            break;
        };
        let Some(&idx) = cands.get(pos) else {
            break;
        };
        // Ruling 57 (1): only a card that HAS a play cost can spend out of the budget. The
        // candidate filter above already asks `is_play_cost_at_most`, so a cost-less card is never
        // offered — this keeps the two in step by type instead of by a silent 0.
        let cost = ctx
            .game
            .own_hand()
            .get(idx)
            .and_then(|c| ctx.registry.get(c))
            .map_or(CardNumber::ABSENT, |d| d.play_cost());
        if !cost.exists() {
            break;
        }
        remaining = remaining.minus(cost).floored(0);
        chosen.push(idx);
    }
    if chosen.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Descending hand-index order: each play removes a card BELOW no later-played index, so the
    // recorded indices never go stale (the BT20-098 multi-PlayCardFromZone lesson).
    chosen.sort_unstable_by(|a, b| b.cmp(a));
    Ok(Outcome::Sequence(
        Simultaneous::PlayWithoutPaying {
            sources: chosen
                .into_iter()
                .map(|index| PlaySource::Zone {
                    player: ctx.controller,
                    zone: Zone::Hand,
                    index,
                })
                .collect(),
            trigger_on_play: true,
            enters_suspended: false,
            then_grant: None,
        }
        .into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-074",
    name: "イーター・レギオン",
    card_type: CardType::Digimon,
    form: Form::Eater,
    colors: &[Color::White],
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        name_exact: Some("御島エリカ"),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HUDIE, crate::TypeTrait::CS],
    properties: &[Property::Alliance, Property::Reboot],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] If you have [Mother Eater] in the breeding area, you may play up to 6 play cost's total worth of Digimon cards with the [Eater] trait from your hand without paying the costs.",
            "【登場時】【進化時】育成エリアに自分の「マザー・イーター」がいるなら、自分の手札から、特徴に「イーター」を持つデジモンカードを登場コスト合計6まで、コストを支払わずに登場できる。",
            "【登場時】【進化時】若育成區存在我方的「母體・侵蝕者」，從我方手牌中，擁有「侵蝕者」特徵合計在登場消耗值6以內的數碼寶貝卡不需耗費消耗值即可登場。",
            "【登场时】【进化时】若我方的养成区中存在“侵食者母体”，则可以从我方的手牌中，不支付费用登场拥有“侵食者”特征且登场费用合计最多为6的数码宝贝卡牌。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_eaters_up_to_six(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_eaters_up_to_six(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ME_EGG: CardDef = CardDef {
        number: "T-ME",
        name: "マザー・イーター",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        play_cost: CardNumber::new(20),
        traits: &[crate::TypeTrait::CS],
        form: Form::Eater,
        ..CardDef::EMPTY
    };
    static ERIKA: CardDef = CardDef {
        number: "T-ERIKA",
        name: "御島エリカ",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::HUDIE, crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static E3A: CardDef = CardDef {
        number: "T-E3A",
        name: "Eateramon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[],
        form: Form::Eater,
        ..CardDef::EMPTY
    };
    static E3B: CardDef = CardDef {
        number: "T-E3B",
        name: "Eaterbmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[],
        form: Form::Eater,
        ..CardDef::EMPTY
    };
    static E4: CardDef = CardDef {
        number: "T-E4",
        name: "Eatercmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[],
        form: Form::Eater,
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // [On Play]: two cost-3 [Eater]s fit the 6-cost budget; the cost-4 no longer fits after the
    // first pick and the budget then hits 0 — both picked cards enter play for free.
    #[test]
    fn on_play_plays_up_to_six_total_cost() {
        let reg = Registry::new(vec![&CARD, &ME_EGG, &E3A, &E3B, &E4]);
        let mut g = base();
        g.players[0].breeding.push(inst(1, &["T-ME"]));
        g.players[0].hand = vec![
            "BT23-074".into(),
            "T-E3A".into(),
            "T-E3B".into(),
            "T-E4".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut picks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => {
                    picks += 1;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(picks, 2, "3 + 3 = 6 exhausts the budget — no third pick");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-E3A".to_string()]),
            "the first cost-3 [Eater] was played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-E3B".to_string()]),
            "the second cost-3 [Eater] was played"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-E4".to_string()],
            "the cost-4 stayed in hand (over the remaining budget)"
        );
        assert_eq!(c.memory, 2, "only Eater Legion's own play cost 8 was paid");
    }

    // The Tamer-source special line: digivolve FROM [Erika Mishima] for cost 3; the
    // [When Digivolving] free-play fires (a breeding [Mother Eater] exists).
    #[test]
    fn digivolves_from_erika_mishima_tamer() {
        let reg = Registry::new(vec![&CARD, &ME_EGG, &ERIKA, &E3A, &FILL]);
        let mut g = base();
        g.memory = 5;
        g.players[0].breeding.push(inst(1, &["T-ME"]));
        g.players[0].battle.push(inst(2, &["T-ERIKA"]));
        g.players[0].hand = vec!["BT23-074".into(), "T-E3A".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 bonus draw (Q6704)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["T-ERIKA".to_string(), "BT23-074".to_string()],
            "digivolved from the Tamer — Erika is now a digivolution card (Q6705)"
        );
        assert_eq!(c.memory, 2, "the special line costs 3 (5 − 3 = 2)");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-E3A".to_string()]),
            "[When Digivolving] played a hand [Eater] for free"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "the digivolution bonus draw happened (Q6704)"
        );
    }

    // No breeding [Mother Eater] → the box does nothing (the hand [Eater]s stay).
    #[test]
    fn no_breeding_mother_eater_no_plays() {
        let reg = Registry::new(vec![&CARD, &E3A]);
        let mut g = base();
        g.players[0].hand = vec!["BT23-074".into(), "T-E3A".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "no gate — the box is silent");
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-E3A".to_string()],
            "nothing was played for free"
        );
    }
}

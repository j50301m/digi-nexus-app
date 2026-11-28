//! BT23-053 Strikedramon（ストライクドラモン） — Digimon / Black / Lv.4 / DP 5000 / play 5 / Champion / Vaccine /
//!   [Dragonkin]·[CS].
//! Digivolve: Black Lv.3: Cost 2. [Special Digivolution Condition] [Digivolve] Lv.3 w/[CS] trait:
//!   Cost 2.
//! [Effect]
//!   [Your Turn] When any of your Option cards are placed in the battle area, this Digimon may
//!     digivolve into a Digimon card with [Cyberdramon] in its name or the [CS] trait in the hand
//!     with the digivolution cost reduced by 2.
//! [Inherited]
//!   [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)
//! Q&A: (no official Q&A)

use crate::card_query::catalog::bt23_053 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_053::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt23_053::DIGIVOLVE_PICK;

/// "a Digimon card with [Cyberdramon] in its name or the [CS] trait".
fn cyberdramon_or_cs(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_CONTAINS_CYBERDRAMON.matches(&d)
            || crate::card_query::catalog::bt23_053::TRAIT_EXACT_1.matches(&d))
}

/// `[Your Turn]` when any of YOUR Option cards are placed in the battle area → this Digimon may
/// digivolve into a matching hand card with the digivolution cost reduced by 2.
fn option_placed_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::OptionPlacedInBattle { owner, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if owner != ctx.controller {
        return Ok(Outcome::Nothing); // "any of YOUR Option cards"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "with the digivolution cost reduced by 2" waives nothing but cost.
    let cands: Vec<usize> = ctx.blast_digivolve_candidates(&me, CardZone::Hand, &cyberdramon_or_cs);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let Some(&sel) = ctx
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
        let Some(into) = cands.get(sel).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: me,
            hand_index: into,
            payment: Payment::PrintedCost { discount: 2 },
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-053",
    name: "ストライクドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[CS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::CS],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When any of your Option cards are placed in the battle area, this Digimon may digivolve into a Digimon card with [Cyberdramon] in its name or the [CS] trait in the hand with the digivolution cost reduced by 2.",
            "【自分のターン】バトルエリアに自分のオプションカードが置かれたとき、このデジモンを手札の名称に「サイバードラモン」を含むか特徴に「CS」を持つデジモンカードに支払う進化コスト-2で進化できる。",
            "【我方回合】我方的行動卡放置在戰鬥區時，此數碼寶貝可以耗費進化消耗值-2進化成手牌中名稱包含「電子龍獸」或擁有「CS」特徵的數碼寶貝卡。",
            "【我方的回合】当我方的战斗区中放置选项卡牌时，可以将此数码宝贝以需支付的进化费用-2进化成手牌中的名称中包含“电子龙兽”或拥有“CS”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OptionPlacedInBattle,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| option_placed_digivolve(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An Option that places itself in the battle area (fires OptionPlacedInBattle).
    static SELF_OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Placemon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceThisOptionInBattle,
                ]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A [Cyberdramon]-named Lv.5 whose line accepts a black Lv.4 for cost 3 (→ pays 1 with the -2).
    static CYB: CardDef = CardDef {
        number: "T-CYB",
        name: "サイバードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: placing your own Option in the battle area lets Strikedramon digivolve into the
    // hand [Cyberdramon] for its line cost minus 2 (3 − 2 = 1).
    #[test]
    fn option_placed_digivolves_with_discount() {
        let reg = Registry::new(vec![&CARD, &SELF_OPT, &CYB]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-053"]));
        g.players[0].hand = vec!["T-OPT".into(), "T-CYB".into()];
        g.players[0].deck = vec!["T-CYB".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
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
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-CYB"),
            "Strikedramon digivolved into the hand [Cyberdramon]"
        );
        assert_eq!(
            me.stack().len(),
            2,
            "the old top became a digivolution card"
        );
        // Option use cost 0; the digivolve paid 3 − 2 = 1 → memory 5 − 1 = 4.
        assert_eq!(
            crate::memory_from(c, 0),
            4,
            "the digivolution cost was reduced by 2"
        );
    }

    // The OPPONENT's placed Option does not trigger the box.
    #[test]
    fn opponent_option_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &SELF_OPT, &CYB]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — they place THEIR Option
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-053"]));
        g.players[0].hand = vec!["T-CYB".into()];
        g.players[1].battle.push(inst(9, &["T-CYB"])); // a black Digimon — §4-22 colour requirement
        g.players[1].hand = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("mine")
                .stack()
                .len(),
            1,
            "no digivolve — the placed Option was the opponent's (and it's their turn)"
        );
    }

    // Inherited [All Turns] +1000 DP while buried.
    #[test]
    fn inherited_grants_1000_dp() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-053", "T-TOP"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000 + 1000,
            "inherited +1000 DP"
        );
    }
}

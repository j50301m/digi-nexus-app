//! BT7-097 Tidal Wave（タイダルウェーブ） — Blue Option, play cost 7.
//! Effect: [Main] Choose up to 2 Digimon cards in the digivolution cards of one of your Digimon and
//!         play them as other Digimon without paying their memory costs.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership: two boxes sharing one body.
//!
//! - `[Security]`: "activate this card's [Main] effect" — the SAME body (shared `run`).
//!
//! References: §4-3-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_097::CARDS_PICK;
use crate::decision::prompt::catalog::bt7_097::HOST_PICK;

/// The controller's battle-area Digimon that have ≥1 Digimon under-card (a §4-3-2 digivolution card).
fn hosts_with_digimon_undercard(ctx: &Ctx) -> Vec<Iid> {
    digimon_instances(ctx, Filter::your_digimon())
        .filter(|inst| {
            inst.under_cards(ctx.registry)
                .any(|(_, d)| d.printed_card_type() == CardType::Digimon)
        })
        .map(|inst| inst.iid())
        .collect()
}

/// The `(stack_index, card)` Digimon under-cards of `host` (strictly below the top).
fn digimon_undercards(ctx: &Ctx, host: Iid) -> Vec<(usize, CardId)> {
    let Some(inst) = ctx.game.instance(&host) else {
        return Vec::new();
    };
    inst.under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| d.printed_card_type() == CardType::Digimon)
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect()
}

fn main_play_under(ctx: &Ctx) -> RunResult {
    // "one of your Digimon" — pick the host (only those with a Digimon under-card).
    let hosts = hosts_with_digimon_undercard(ctx);
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(host) = ctx
        .pick_from_iids_prompt(hosts, 1, 1, &HOST_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    // "up to 2" of that host's Digimon under-cards — a mass pick (label only, no yes-no gate).
    let cands = digimon_undercards(ctx, host.clone());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let locations: Vec<_> = cands
        .iter()
        .map(|&(position, _)| (host.clone(), position))
        .collect();
    let mut indices = ctx.for_play(
        ctx.controller,
        CardZone::Under,
        ctx.choose_under_locations_prompt(&locations, (0, 2), &CARDS_PICK),
    )?;
    if indices.is_empty() {
        return Ok(Outcome::Nothing);
    }
    indices.sort_unstable_by_key(|card| std::cmp::Reverse(card.position()));
    let ops: Vec<Op> = Simultaneous::PlayWithoutPaying {
        sources: indices
            .into_iter()
            .map(|card| PlaySource::Under { card })
            .collect(),
        trigger_on_play: true,
        enters_suspended: false,
        then_grant: None,
    }
    .into_ops();
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-097",
    name: "タイダルウェーブ",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(7),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Choose up to 2 Digimon cards in the digivolution cards of one of your Digimon and play them as other Digimon without paying their memory costs.",
                "【メイン】自分のデジモン1体の進化元のデジモンカード2枚までを選び、そのカードをコストを支払わずに別のデジモンとして登場させる。",
                "【主要】選擇我方1隻數碼寶貝的進化元中至多2張數碼寶貝卡，該卡片不需耗費消耗值即可以新的數碼寶貝登場。",
                "【主要】从我方1只数码宝贝的进化源中选择最多2张数码宝贝卡牌，不支付费用将其作为另外的数码宝贝登场。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_play_under(ctx),
        }),
        // [Security]: activate this card's [Main] effect (same body).
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_play_under(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static UNDER_A: CardDef = CardDef {
        number: "T-UA",
        name: "Undera",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static UNDER_B: CardDef = CardDef {
        number: "T-UB",
        name: "Underb",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static REDFIELD: CardDef = CardDef {
        number: "T-RF",
        name: "Bluefield",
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

    // [Main]: from a host with 2 Digimon under-cards, play BOTH as fresh Digimon for free.
    #[test]
    fn main_plays_two_undercards() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER_A, &UNDER_B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 9;
        g.next_iid = 50;
        // host iid 1: [UNDER_B(o0), UNDER_A(o1), HOST top] → two Digimon under-cards.
        g.players[0]
            .battle
            .push(inst(1, &["T-UB", "T-UA", "T-HOST"]));
        g.players[0].hand = vec!["BT7-097".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // host
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options.len(), 2, "both Digimon under-cards are candidates");
                    e.answer_choice(Answer::Indices(vec![0, 1])) // both
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Both under-cards now stand as their own Digimon; the host keeps only its top.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-UA".to_string()]),
            "UNDER_A played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-UB".to_string()]),
            "UNDER_B played"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["T-HOST".to_string()],
            "the host kept only its top card"
        );
    }

    // [Security]: activate the [Main] (play 1 under-card) off a security check.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER_A, &REDFIELD]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks; p0's revealed [Security] = this card
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 60;
        g.players[1].battle.push(inst(1, &["T-RF"])); // attacker
        // p0 has a host with one Digimon under-card to play from on the security activation.
        g.players[0].battle.push(inst(2, &["T-UA", "T-HOST"]));
        g.players[0].security = vec!["BT7-097".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // host
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the under-card
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-UA".to_string()]),
            "the [Security] [Main] played the under-card as a fresh Digimon"
        );
    }
}

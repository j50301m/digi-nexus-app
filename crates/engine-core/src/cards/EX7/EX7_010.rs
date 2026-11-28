//! EX7-010 Deputymon（リボルモン） — Red Digimon, Lv.4, DP 6000, play cost 6, Champion, Vaccine, [Mutant].
//! Digivolve: Red Lv.3: Cost 2.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.3 w/[Three Musketeers] in text: Cost 2.
//! [Effect]
//!   [When Digivolving] [When Attacking] [Once Per Turn] You may trash any 1 Option card from 1
//!     Digimon's digivolution cards.
//!   [Your Turn] This Digimon gains the [Three Musketeers] trait.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! Q&A:
//!   Q3830 — the [When Digivolving]/[When Attacking] effect may choose an Option under EITHER YOUR OR
//!           YOUR OPPONENT's Digimon .
//!   Q3831 — the [Your Turn] "gains the [Three Musketeers] trait" effect applies ONLY while this card
//!           is in the BATTLE AREA during your turn; in any other zone (hand / trash / dv card) it is
//!           NOT referenceable as a [Three Musketeers] card.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_010::TRASH_GATE;
use crate::decision::prompt::catalog::ex7_010::TRASH_PICK;

/// `[When Digivolving]`/`[When Attacking][Once Per Turn]`: you may trash 1 Option card from ANY
/// Digimon's digivolution cards (Q3830 — your or your opponent's).
fn trash_option_from_dv(ctx: &ActivationCtx) -> RunResult {
    // The pool: under-cards (strictly below the top) that are Option cards, on ANY Digimon.
    let mut pool: Vec<(Iid, usize, CardId)> = Vec::new();
    for iid in ctx.all_digimons(Filter::any_digimon()) {
        if let Some(inst) = ctx.game.instance(&iid) {
            for (pos, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
                if d.is_option_card() {
                    pool.push((iid.clone(), pos, source_id.to_string()));
                }
            }
        }
    }
    if pool.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&TRASH_GATE, |ctx| {
        let hosts: Vec<_> = pool.iter().map(|(host, _, _)| host.clone()).collect();
        let Some(stack_index) = ctx.choose_under_card_from_hosts_prompt(
            &hosts,
            |card| card.is_option_card(),
            &TRASH_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let host = stack_index.host();

        Ok(Outcome::Sequence(vec![Op::TrashDigivolutionAt {
            iid: host,
            stack_indices: vec![stack_index],
            count: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-010",
    name: "リボルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Three Musketeers] in text: Cost 2 (`in_text`).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            in_text: Some(TextToken::ThreeMusketeers),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving] [When Attacking] [Once Per Turn]",
            "【進化時】【アタック時】[ターンに1回]",
            "【進化時】【攻擊時】［每回合1次］",
            "【进化时】【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Digivolving] [When Attacking] [Once Per Turn] You may trash any 1 Option card from 1 Digimon's digivolution cards.",
            "【進化時】【アタック時】[ターンに1回]デジモン1体の進化元から、オプションカード1枚を選んで破棄できる。",
            "【進化時】【攻擊時】［每回合1次］從1隻數碼寶貝的進化元中，可以選擇並廢除1張行動卡。",
            "【进化时】【攻击时】[每回合1次]可以选择并丢弃1只数码宝贝进化源中的1张选项卡牌。",
        ),
    }],
    effects: &[
        // ONE box for "[When Digivolving] [When Attacking] [Once Per Turn]" — a single shared §15-14-1
        // once-per-turn key across both triggers (`When::WhenDigivolvingOrAttacking`).
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| trash_option_from_dv(ctx),
            },
        ),
    ],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::AddTrait("三銃士")],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(2000)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optcard",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPPMON: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    /// A red Lv.3 for EX7-010 to digivolve off.
    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &OPT, &OPPMON, &LV3])
    }

    /// The board both triggers are driven from: p0's Lv.3 (iid 1) and an opponent Digimon (iid 2)
    /// carrying one Option as its single digivolution card.
    fn board_with_option_under_opponent() -> Game {
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-L3"]));
        g.players[1].battle.push(inst(2, &["T-OPT", "T-OPP"]));
        g.players[0].deck = vec!["T-L3".into()]; // §8-1-3 digivolve draw
        g
    }

    // Q3830 via [When Digivolving]: the trash box may take an Option under the OPPONENT's Digimon.
    #[test]
    fn when_digivolving_trashes_option_under_opponent_digimon() {
        let reg = registry();
        let mut g = board_with_option_under_opponent();
        g.players[0].hand = vec!["EX7-010".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0])], // gate yes; a single candidate needs no pick
        );
        let c = e.committed();
        let victim = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the opponent Digimon is still there");
        assert_eq!(victim.stack(), vec!["T-OPP".to_string()]);
        assert!(c.players[1].trash.iter().any(|x| x == "T-OPT"));
    }

    // The SAME box also fires on [When Attacking] (one shared once-per-turn key).
    #[test]
    fn when_attacking_trashes_option_under_opponent_digimon() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX7-010"]));
        g.players[1].battle.push(inst(2, &["T-OPT", "T-OPP"]));
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Indices(vec![0])],
        );
        let c = e.committed();
        let victim = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the opponent Digimon is still there");
        assert_eq!(victim.stack(), vec!["T-OPP".to_string()]);
    }

    // Declining the "you may" leaves the Option where it is.
    #[test]
    fn declining_the_gate_trashes_nothing() {
        let reg = registry();
        let mut g = board_with_option_under_opponent();
        g.players[0].hand = vec!["EX7-010".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("still there")
                .stack(),
            vec!["T-OPT".to_string(), "T-OPP".to_string()]
        );
    }

    // No Option in any digivolution stack → the "you may" is never even offered.
    #[test]
    fn no_option_in_dv_cards_skips() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-L3"]));
        g.players[1].battle.push(inst(2, &["T-OPP"])); // no under-cards
        g.players[0].hand = vec!["EX7-010".into()];
        g.players[0].deck = vec!["T-L3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack()
                .last()
                .map(String::as_str),
            Some("EX7-010")
        );
    }

    #[test]
    fn inherited_your_turn_dp_2000() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-010", "T-HOST"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1).contains(&Modifier::Dp(2000)),
            "inherited [Your Turn] +2000 DP applies on your turn"
        );
    }
}

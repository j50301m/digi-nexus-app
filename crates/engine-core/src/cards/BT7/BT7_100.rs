//! BT7-100 Qualialise Blast（クオリアライズブラスト） — Yellow Option, play cost 5.
//! Effect: When using this card from your hand, its memory cost is equal to the number of cards in
//!         your security stack.
//!         [Main] 1 of your opponent's Digimon gets -3000 DP for the turn. Then, 1 of your [Rasenmon]
//!         gains ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.)
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! - `option_payment_cost` (M3): "when using this card from your hand, the memory cost = the number of cards
//!   in your security stack" (Q1667: empty security ⇒ cost 0). Consumed by the option-use cost path
//!   (the `self_iid` is the `Iid::MAX` sentinel — the card is in hand; read the controller's security
//!   length). The printed cost 5 is overridden; `play_cost_mods` would subtract on top (none here).
//! - `[Main]` (`ActiveAt::Hand`): (1) -3000 DP this turn to 1 opponent Digimon (`Op::ModifyDp`); (2)
//!   "Then, 1 of your [Rasenmon] gains ＜Security Attack +1＞ for the turn" — a name-exact [Rasenmon]
//!   pick → `Op::GrantKeyword{SecurityAttack(1)}`. Q1668: the [Rasenmon] must ALREADY be in play when
//!   this card is used — a later-played one can't be targeted. The Then continuation applies the
//!   DP reduction before reading the Rasenmon candidates; no rule check runs between these steps.
//!   No candidate skips only the keyword step.
//! - `[Security]`: `Op::ReturnThisSecurityCard` adds the revealed card to its owner's hand.

use crate::card_query::catalog::bt7_100 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_100::DP_PICK;
use crate::decision::prompt::catalog::bt7_100::RASEN_PICK;

/// M3: the option-use cost = the controller's security count (Q1667: 0 when empty). The `ctx`'s
/// `self_iid` is the in-hand `Iid::MAX` sentinel, so read the controller's security defensively.
fn security_count_cost(c: &PersistentCtx) -> i32 {
    c.game.security_len(c.controller) as i32
}

fn qualialise_blast(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (1) "1 of your opponent's Digimon gets -3000 DP for the turn."
    if let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: -3000,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        grant_to_rasenmon(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| grant_to_rasenmon(ctx)))
    }
}

fn grant_to_rasenmon(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // (2) "Then, 1 of your [Rasenmon] gains ＜Security Attack +1＞ for the turn." Q1668: must already
    //     be in play (this effect never plays one — the candidate set is the [Rasenmon] in play now).
    if let Some(rasen) = ctx.pick_digimon_prompt(
        Filter::your_digimon().matches_name(&query::NAME_EXACT_1),
        false,
        &RASEN_PICK,
    )? {
        ops.push(Op::GrantKeyword {
            targets: vec![rasen],
            keyword: Kw::SecurityAttack(1),
            duration: Duration::ThisTurn,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT7-100",
    name: "クオリアライズブラスト",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(5), // overridden at use time by `option_payment_cost`
    option_payment_cost: Some(security_count_cost),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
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
                "[Main] 1 of your opponent's Digimon gets -3000 DP for the turn. Then, 1 of your [Rasenmon] gains ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.)",
                "【メイン】このターンの間、相手のデジモン1体のDPを-3000する。その後、このターンの間、自分の「ラセンモン」1体は≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
                "【主要】此回合內，對方1隻數碼寶貝的DP值-3000。之後，在這個回合，我方1隻「螺旋獸」獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
                "【主要】本回合中，对方1只数码宝贝的DP-3000。此后，本回合中，我方的1只“螺旋兽”获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| qualialise_blast(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A name-exact "Rasenmon" (yellow) — the §4-22 source AND the ＜Security Attack +1＞ target.
    static RASEN: CardDef = CardDef {
        number: "T-RAS",
        name: "ラセンモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A plain yellow Digimon — a §4-22 source that is NOT a [Rasenmon].
    static YELLOW: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The option-use cost equals the security count. With 3 security + a Rasenmon, using it pays 3
    // memory, gives the foe -3000 DP, and the Rasenmon gains ＜Security Attack +1＞.
    #[test]
    fn option_payment_cost_equals_security_and_applies_effects() {
        let reg = Registry::new(vec![&CARD, &RASEN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-100".into()];
        g.players[0].battle.push(inst(1, &["T-RAS"])); // a Rasenmon in play (Q1668)
        g.players[0].security = vec!["T-FOE".into(), "T-FOE".into(), "T-FOE".into()]; // 3 → cost 3
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let start = crate::memory_from(&g, 0);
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    assert_eq!(
                        crate::effective_dp(e.game(), &reg, 10),
                        9000,
                        "DP reduction precedes keyword choice"
                    );
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            start - crate::memory_from(c, 0),
            3,
            "paid the security-count cost (3)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            12000 - 3000,
            "-3000 DP for the turn"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "Rasenmon gained ＜Security Attack +1＞"
        );
    }

    // Q1667: empty security ⇒ cost 0.
    #[test]
    fn empty_security_costs_zero() {
        let reg = Registry::new(vec![&CARD, &RASEN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-100".into()];
        g.players[0].battle.push(inst(1, &["T-RAS"]));
        g.players[0].security = vec![]; // empty → cost 0
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let start = crate::memory_from(&g, 0);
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![1])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            start - crate::memory_from(e.committed(), 0),
            0,
            "empty security ⇒ cost 0"
        );
    }

    // Q1668: with NO Rasenmon in play, the ＜Security Attack +1＞ step is skipped (still gives -3000).
    #[test]
    fn no_rasenmon_skips_security_attack() {
        let reg = Registry::new(vec![&CARD, &RASEN, &FOE, &YELLOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-100".into()];
        // A yellow non-Rasenmon source for §4-22, but NO Rasenmon to receive the keyword.
        g.players[0].battle.push(inst(1, &["T-YEL"]));
        g.players[0].security = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            12000 - 3000,
            "-3000 DP still applied"
        );
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "no Rasenmon → no ＜Security Attack +1＞"
        );
    }

    // [Security]: the revealed card returns to its owner's hand.
    #[test]
    fn security_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FOE"]));
        g.players[0].security = vec!["BT7-100".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(e.committed().players[0].hand.iter().any(|x| x == "BT7-100"));
    }
}

//! BT9-017 Gallantmon (X Antibody)（デュークモンX抗体） — Red Digimon, Lv.6, DP 12000, play cost 12, Mega,
//! [Holy Warrior]/[Royal Knight]/[X Antibody], Virus.
//! Digivolve: Red Lv.5: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 1 from [Gallantmon]
//!         [When Digivolving] Delete 1 of your opponent's Digimon with the lowest DP. If no Digimon
//!           is deleted by this effect, unsuspend this Digimon.
//!         [Your Turn][Once Per Turn] When an opponent's Digimon is deleted, if [Gallantmon] or
//!           [X Antibody] is in this Digimon's digivolution cards, trash the top card of your
//!           opponent's security stack.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1812, Q1813, Q1814, Q1815.

use crate::card_query::catalog::bt9_017 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_017::DELETE_LOWEST;

/// Whether `iid` has a card NAMED [Gallantmon] or [X Antibody] among its digivolution cards
/// (under-stack, strictly below the top). Q1815: a NAME match, NOT the trait.
fn has_named_dv_card(ctx: &Ctx, iid: Iid) -> bool {
    ctx.game.instance(&iid).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            query::NAME_EXACT_GALLANTMON.matches(&d) || query::NAME_EXACT_X_ANTIBODY.matches(&d)
        })
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let min_dp = CardNumber::lowest(opps.iter().map(|iid| ctx.dp(iid)));
    if !min_dp.exists() {
        // No opponent Digimon → "no Digimon is deleted" → unsuspend self.
        return Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]));
    };
    let ties: Vec<Iid> = opps
        .into_iter()
        .filter(|iid| ctx.dp(iid) == min_dp)
        .collect();
    let target = if ties.len() == 1 {
        ties.first().cloned()
    } else {
        ctx.pick_from_iids_prompt(ties, 1, 1, &DELETE_LOWEST)?
            .first()
            .cloned()
    };
    delete_or_else(ctx, target, move |_ctx| {
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    })
}

fn on_opponent_digimon_deleted(ctx: &Ctx) -> RunResult {
    // [Your Turn] + the deleted card must be an OPPONENT's Digimon (any cause).
    if !opponent_digimon_deleted_on_your_turn(ctx) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !has_named_dv_card(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-017",
    name: "デュークモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 1,
            name_exact: Some("デュークモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::X_ANTIBODY,
    ],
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
                "[When Digivolving] Delete 1 of your opponent's Digimon with the lowest DP. If no Digimon is deleted by this effect, unsuspend this Digimon.",
                "【進化時】最もDPの低い相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったとき、このデジモンをアクティブにする。",
                "【進化時】消滅對方1隻DP值最低的數碼寶貝。以此效果沒有消滅對方的數碼寶貝時，此數碼寶貝置為活動狀態。",
                "【进化时】消灭对方1只DP最低的数码宝贝。当通过此效果没有消灭对方的数码宝贝时，将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an opponent’s Digimon is deleted, if [Gallantmon] or [X Antibody] is in this Digimon’s digivolution cards, trash the top card of your opponent's security stack.",
                "【自分のターン】[ターンに1回]相手のデジモンが消滅したとき、このデジモンの進化元に、「デュークモン」か「X抗体」があるなら、相手のセキュリティを上から1枚破棄する。",
                "【我方回合】［每回合1次］對方的數碼寶貝消滅時，此數碼寶貝的進化元中，若有「紅蓮騎士獸」或「X抗體」時，從對方安全區最上面廢除1張卡片。",
                "【我方的回合】[每回合1次]当对方的数码宝贝被消灭时，若此数码宝贝的进化源中存在“公爵兽”或“X抗体”，丢弃对方安防区最上方的1张卡牌。",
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
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| on_opponent_digimon_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GALLANT: CardDef = CardDef {
        number: "T-GAL",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] from [Gallantmon]: deletes the lowest-DP opponent (3000), AND because a
    // [Gallantmon] dv-card is present, the [Your Turn] OnAnyDeletion box then trashes the opponent's
    // top security card.
    #[test]
    fn digivolving_deletes_lowest_and_trashes_security() {
        let reg = Registry::new(vec![&CARD, &GALLANT, &LOW, &HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-GAL"])); // Gallantmon source → a dv-card
        g.players[0].hand = vec!["BT9-017".into()];
        g.players[0].deck = vec!["T-GAL".into()];
        g.players[1].battle.push(stack_of(10, &["T-LOW"])); // 3000 = lowest
        g.players[1].battle.push(stack_of(11, &["T-HIGH"])); // 11000
        g.players[1].security = vec!["T-HIGH".into(), "T-LOW".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // Both digivolve lines match (printed + name_exact) → pick the cheapest line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "lowest-DP (3000) deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 11000 survives"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's top security was trashed"
        );
    }

    // [When Digivolving] with no opponent Digimon: "no Digimon is deleted" → unsuspend self.
    #[test]
    fn digivolving_unsuspends_self_when_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &GALLANT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        let mut src = stack_of(1, &["T-GAL"]);
        src.suspended = true; // suspended (e.g. it attacked) — the unsuspend should rotate it back
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["BT9-017".into()];
        g.players[0].deck = vec!["T-GAL".into()];
        // no opponent Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // Both digivolve lines match (printed + name_exact) → pick the cheapest line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "no opponent Digimon ⇒ unsuspend self"
        );
    }

    // Q1814: two Digimon tied for lowest DP, one of them can't be deleted by effects —
    // you may pick the immune one; the deletion is prevented, "no Digimon is deleted by this
    // effect" is read from the applied report ⇒ this Digimon unsuspends.
    #[test]
    fn digivolving_unsuspends_self_when_the_chosen_tied_lowest_is_immune() {
        static IMMUNE_LOW: CardDef = CardDef {
            number: "T-IMMLOW",
            name: "Immunelowmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GALLANT, &LOW, &IMMUNE_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        let mut src = stack_of(1, &["T-GAL"]);
        src.suspended = true;
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["BT9-017".into()];
        g.players[0].deck = vec!["T-GAL".into()];
        g.players[1].battle.push(stack_of(10, &["T-LOW"])); // 3000, deletable
        g.players[1].battle.push(stack_of(11, &["T-IMMLOW"])); // 3000, immune
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_tie_pick = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10, 11], "the tie is offered whole (Q1814)");
                    saw_tie_pick = true;
                    e.answer_choice(Answer::Iids(vec![11])) // deliberately the immune one
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_tie_pick);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the immune target survives"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the other tied Digimon was never targeted"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "chosen but not deleted ⇒ unsuspend self (Q1814)"
        );
    }
}

//! BT14-067 Ebemon（イーバモン） — digimon / black / Lv.6 / DP 11000 / play 11 / Mega / Virus / [Cyborg].
//! Digivolve: colors black; cost 3; level 5.
//! Effect: 【登場時】【進化時】相手のデッキの上から3枚オープンする。その中のデジモンカード1枚を選び、選んだカードの登場コスト合計まで、相手のデジモンを消滅させる。オープンしたカードはデッキの上か下だけに戻す。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_067::CHOOSE_DIGI;
use crate::decision::prompt::catalog::bt14_067::DELETE_PICK;
use crate::decision::prompt::catalog::bt14_067::TOP_GATE;

fn reveal_choose_delete_return(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: 1 - ctx.controller,
            n: 3,
        }],
        |ctx, applied| match applied.reveal_batch(0) {
            Some(batch) => choose_delete(ctx, batch),
            None => Ok(Outcome::Nothing),
        },
    ))
}

fn choose_delete(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let revealed = ctx.revealed(&batch.clone());
    let mut ops: Vec<Op> = Vec::new();
    // "Choose 1 Digimon card among them" — its play cost is the deletion cap (Q2439). Only revealed
    // Digimon cards are candidates; with none, the choose + delete is skipped (the return still runs).
    if revealed.iter().any(|card| card.is_digimon_card())
        && let Some(&offset) = pick_cards_from_revealed_where(
            ctx,
            &revealed,
            |card| card.is_digimon_card(),
            1,
            1,
            &CHOOSE_DIGI,
        )?
        .first()
    {
        // The chosen card's play cost = the sum cap. Ruling 57 (2) — a DERIVED cap whose
        // reference card has NO play cost: the numeric comparison cannot be established, so
        // NO card satisfies it (not 0, which would let a real play-cost-0 Digimon through,
        // and not infinity, which has no basis at all). The reveal-and-return below still
        // runs — only the delete is skipped. PROVENANCE: Derived from official distinction
        // between absence and numeric play cost; no direct card-specific Q&A located.
        let cap = revealed_at(&revealed, offset).map_or(CardNumber::ABSENT, |c| c.play_cost());
        if cap.exists() {
            // "delete up to its play cost's total worth of your opponent's Digimon" —
            // sum-capped on the PLAY-COST axis (Q2439); at least one target is required (§1-3-6).
            let pool = ctx.all_digimons(Filter::opponent_digimon());
            let chosen = ctx.pick_from_iids_sum_capped_play_cost_prompt(pool, cap, &DELETE_PICK)?;
            let batch_targets = chosen;
            ops.extend(
                Simultaneous::Delete {
                    targets: batch_targets,
                }
                .into_ops(),
            );
        }
    }

    if ops.is_empty() {
        return return_revealed(ctx, batch);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        return_revealed(ctx, batch)
    }))
}

fn return_revealed(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let revealed = ctx.revealed(&batch.clone());
    let mut to_top_offsets = Vec::new();
    for card in &revealed {
        if ctx.with_revealed(&revealed, ctx.choose_yesno_prompt(&TOP_GATE))? {
            to_top_offsets.push(card.offset);
        }
    }
    Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
        batch,
        to_top_offsets,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-067",
    name: "イーバモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] Your opponent reveals the top 3 cards of their deck. Choose 1 Digimon card among them, and delete up to its play cost's total worth of your opponent's Digimon. Return the revealed cards to the top or bottom of the deck.",
            "【登場時】【進化時】相手のデッキの上から3枚オープンする。その中のデジモンカード1枚を選び、選んだカードの登場コスト合計まで、相手のデジモンを消滅させる。オープンしたカードはデッキの上か下だけに戻す。",
            "【登場時】【進化時】從對方卡組最上面翻開3張卡片。選擇其中1張數碼寶貝卡，消滅對方合計在選擇的卡片的登場消耗值以內的數碼寶貝。將翻開的卡片只放回卡組上面或下面。",
            "【登场时】【进化时】翻开对方卡组最上方的3张卡牌。选择其中的1张数码宝贝卡牌，消灭对方登场费用合计最多为选中卡牌登场费用的数码宝贝。将翻开的卡牌仅放回到其卡组最上方或最下方。",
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
                run: |ctx| reveal_choose_delete_return(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_choose_delete_return(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A revealed Digimon card with play cost 5 (the deletion cap in the test).
    static DECK_DIGI5: CardDef = CardDef {
        number: "T-DD5",
        name: "DeckDigi5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A non-Digimon (Option) revealed card — not a "choose 1 Digimon card" candidate.
    static DECK_OPT: CardDef = CardDef {
        number: "T-DO",
        name: "DeckOption",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // Opponent FIELD Digimon: a 3-cost one (deletable under a 5-cap) and a 6-cost one (NOT, alone).
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &DECK_DIGI5, &DECK_OPT, &OPP3, &OPP6])
    }

    // [On Play]: reveal top 3 (a play-cost-5 Digimon among them). Choose it → delete opponent Digimon
    // whose total play cost ≤ 5 → here the 3-cost one (the 6-cost one alone exceeds 5). Return cards.
    #[test]
    fn on_play_chooses_digimon_and_sum_capped_deletes() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10; // The printed 11-cost play crosses zero after this effect finishes.
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-067".into()];
        // Opponent deck top 3 (top→bottom) = T-DD5(digi5), T-DO(opt), T-DO(opt).
        g.players[1].deck = vec!["T-DO".into(), "T-DO".into(), "T-DD5".into()];
        g.players[1].battle.push(inst(10, &["T-O3"])); // play cost 3 → deletable under cap 5
        g.players[1].battle.push(inst(11, &["T-O6"])); // play cost 6 → exceeds cap 5 alone
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // Choose the 1 revealed Digimon card (only T-DD5 is a candidate → index 0).
                DecisionKind::ChooseCards { .. } => {
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![0]))
                }
                // The sum-capped delete pick: delete iid 10 (cost 3 ≤ 5).
                DecisionKind::ChooseDigimonSumCapped { .. } => {
                    resume_with_reveal_order(&mut e, Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(
                        !e.game().players[1].battle.iter().any(|i| i.iid == 10),
                        "the deletion must finish before any return question"
                    );
                    assert!(
                        e.game().players[1].deck.is_empty(),
                        "public cards remain held"
                    );
                    resume_with_reveal_order(&mut e, Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 3-cost opp Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 6-cost opp Digimon survived (over cap)"
        );
        assert_eq!(
            c.players[1].deck.len() + c.players[1].hand.len(),
            opp_deck_before,
            "all revealed cards returned; the next player's normal draw conserves them"
        );
    }

    // No Digimon among the revealed 3 → no choose / delete; the cards still return.
    #[test]
    fn no_revealed_digimon_no_delete() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-067".into()];
        g.players[1].deck = vec!["T-DO".into(), "T-DO".into(), "T-DO".into()]; // all Options
        g.players[1].battle.push(inst(10, &["T-O3"]));
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = resume_with_reveal_order(&mut e, Answer::Bool(true)); // return each revealed card to the TOP
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no revealed Digimon → opp Digimon survives"
        );
        assert_eq!(
            c.players[1].deck.len() + c.players[1].hand.len(),
            opp_deck_before,
            "revealed cards returned before the next player's normal draw"
        );
    }

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // [When Digivolving]: same reveal + choose + sum-capped-delete + return effect.
    #[test]
    fn when_digivolving_chooses_digimon_and_sum_capped_deletes() {
        let reg = Registry::new(vec![&CARD, &DECK_DIGI5, &DECK_OPT, &OPP3, &OPP6, &SRC5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT14-067".into()];
        g.players[0].deck = vec!["T-DO".into(); 2]; // §8-1-3 draw filler
        g.players[1].deck = vec!["T-DO".into(), "T-DO".into(), "T-DD5".into()];
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].battle.push(inst(11, &["T-O6"]));
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => {
                    resume_with_reveal_order(&mut e, Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimonSumCapped { .. } => {
                    resume_with_reveal_order(&mut e, Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    resume_with_reveal_order(&mut e, Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 3-cost opp Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 6-cost opp Digimon survived (over cap)"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before,
            "all revealed cards returned to the deck"
        );
    }
}

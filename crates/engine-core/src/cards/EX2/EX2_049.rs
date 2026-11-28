//! EX2-049 ADR-01 Jeri（ADR-01=ジュリ） — Digimon / White / Level none / DP 5000 / play 5.
//! Traits: [D-Reaper] / [Espionage Agent].
//! [Effect]
//!   [Main] You may suspend this Digimon to reveal the top 5 cards of your deck. Place 1 [ADR-02
//!     Searcher] among them under 1 of your [Mother D-Reaper]s as its bottom digivolution card. Place
//!     the remaining cards at the bottom of your deck in any order.
//! [Inherited] (none) · [Security] (none)
//! Q&A:
//!   Q3344 — you MAY activate this [Main] even with NO [Mother D-Reaper] in play (you still suspend,
//!           reveal, and send everything to the deck bottom — nothing gets placed).
//!
//! - `[Main]`: the "you may suspend this Digimon" is the optional §15-7 cost → a labeled yes/no gate
//!   (offered only when this Digimon is unsuspended). Once suspended, "Place 1 [ADR-02 Searcher] …" is
//!   mandatory when both a host [Mother D-Reaper] and a revealed [ADR-02 Searcher] exist.
//!
//! - `[Main]`: the public reveal batch retains every slot until the selected Searcher is placed
//!   directly as the Mother's bottom digivolution card and the rest return to the deck bottom.

use crate::card_query::catalog::ex2_049 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_049::HOST_PROMPT;
use crate::decision::prompt::catalog::ex2_049::SEARCHER_PROMPT;
use crate::decision::prompt::catalog::ex2_049::SUSPEND_GATE_PROMPT;

const MAIN_REVEAL_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };

        // The §15-7 cost is "suspend this Digimon" — needs it unsuspended.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        // §15-7-2: the reveal and every choice under it happen only once the cost was actually paid.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE_PROMPT),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::reveal(
                p,
                5,
                RevealRemainder::DeckBottom,
                move |ctx, batch| place_revealed_searcher(ctx, batch, p),
            ))
        }),
    }),
};

fn place_revealed_searcher(ctx: &Ctx, batch: RevealBatch, p: Pid) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    // Host [Mother D-Reaper]s (Digi-Egg tops — scan battle directly).
    let hosts: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
        })
        .map(|i| i.iid())
        .collect();
    // [ADR-02 Searcher] offsets among the revealed.
    let searcher_offsets: Vec<DeckOffset> =
        revealed_offsets_where(&reveal, |d| d.matches_name(&query::NAME_EXACT_2));

    // No host or no searcher → reveal and send all 5 to the deck bottom (Q3344).
    if hosts.is_empty() || searcher_offsets.is_empty() {
        return Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
            batch,
            to_top_offsets: Vec::new(),
        }]));
    }

    // Mandatory: pick 1 [ADR-02 Searcher] among the revealed, then the host Mother.
    let picked = pick_cards_from_revealed_where(
        ctx,
        &reveal,
        |d| d.matches_name(&query::NAME_EXACT_2),
        1,
        1,
        &SEARCHER_PROMPT,
    )?;
    let Some(chosen_offset) = picked.first().copied() else {
        return Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
            batch,
            to_top_offsets: Vec::new(),
        }]));
    };
    let host = match hosts.as_slice() {
        [only] => only.clone(),
        _ => match ctx
            .with_revealed(
                &reveal,
                ctx.pick_from_iids_prompt(hosts, 1, 1, &HOST_PROMPT),
            )?
            .into_iter()
            .next()
        {
            Some(h) => h,
            None => {
                return Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
                    batch,
                    to_top_offsets: Vec::new(),
                }]));
            }
        },
    };
    Ok(Outcome::Sequence(vec![
        Op::PlaceRevealedUnder {
            batch: batch.clone(),
            offsets: vec![chosen_offset],
            host,
            below_top: false,
        },
        Op::ReturnRevealed {
            batch,
            to_top_offsets: Vec::new(),
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-049",
    name: "ADR-01=ジュリ",
    card_type: CardType::Digimon,
    form: Form::DReaper,
    colors: &[Color::White],
    level: CardNumber::ABSENT,
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::ESPIONAGE_AGENT],
    effect_texts: &[EffectText {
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
            "[Main] You may suspend this Digimon to reveal the top 5 cards of your deck. Place 1 [ADR-02 Searcher] among them under 1 of your [Mother D-Reaper]s as its bottom digivolution card. Place the remaining cards at the bottom of your deck in any order.",
            "【メイン】このデジモンをレストさせることで、自分のデッキの上から5枚オープンする。その中の「ADR-02=サーチャー」1枚を自分の「マザー デ・リーパー」1体の進化元の1番下に置く。残ったカードは好きな順番でデッキの下に戻す。",
            "【主要】使此數碼寶貝休息，並從我方卡組最上面翻開5張卡片。將其中1張「ADR-02=搜索者」放在我方1隻「母型數碼死神」的進化元最下面。其餘卡片依任意順序放回卡組下面。",
            "【主要】可将此数码宝贝转换为休息状态，并翻开我方卡组最上方的5张卡牌。将其中1张“ADR-02=搜索者”置于我方1只“母型数码死神”的进化源最下方。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            // §15-8-4-4-1: an activation-type box may only be declared while its cost can be
            // performed — an already-suspended or suspend-locked source cannot pay.
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.self_iid.clone().is_some_and(|me| {
                    !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
                })
            })),
            stages: &MAIN_REVEAL_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MOTHER: CardDef = CardDef {
        number: "EX2-007",
        name: "マザー デ・リーパー",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        dp: CardNumber::new(15000),
        traits: &[],
        form: Form::DReaper,
        ..CardDef::EMPTY
    };
    static SEARCHER: CardDef = CardDef {
        number: "ADR-02=サーチャー",
        name: "ADR-02=サーチャー",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[],
        form: Form::DReaper,
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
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

    // [Main]: suspend Jeri, reveal 5, place the revealed [ADR-02 Searcher] under the Mother, rest to
    // deck bottom.
    #[test]
    fn main_places_searcher_under_mother() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &SEARCHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-049"])); // Jeri
        g.players[0].battle.push(inst(2, &["EX2-007"])); // Mother D-Reaper host
        // top-5 include an ADR-02 Searcher.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "ADR-02=サーチャー".into(),
            "T-FILL".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let jeri = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("jeri");
        assert!(jeri.suspended, "Jeri suspended as the cost");
        let mother = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("mother");
        assert!(
            mother.stack().iter().any(|x| x == "ADR-02=サーチャー"),
            "the searcher is under the Mother D-Reaper"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"ADR-02=サーチャー".to_string()),
            "the searcher did not stay in hand"
        );
        assert!(
            !e.events().iter().any(|event| matches!(event,
                ClientEvent::Moved { to: Zone::Hand, cards, .. }
                    if cards.iter().any(|card| card.as_deref() == Some("ADR-02=サーチャー"))
            )),
            "the Searcher moved directly from the public reveal, without a hand-add event"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-8-4-4-1: a suspend LOCK bars the cost just as being suspended does.
    #[test]
    fn main_not_offered_while_suspend_locked() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &SEARCHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(suspend_locked(inst(1, &["EX2-049"])));
        g.players[0].battle.push(inst(2, &["EX2-007"]));
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "a suspend-locked Jeri cannot declare the [Main]: {legal:?}"
        );
    }
}

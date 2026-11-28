//! BT17-063 Darcmon（ダルクモン） — Digimon / Purple·Yellow / Lv.4 / DP 5000 / play 5 / Champion / Vaccine / [Angel].
//! Digivolve: Purple·Yellow Lv.3: Cost 3.
//! [Effect] [Special Digivolution Condition] [Digivolve] [HippoGryphonmon]: Cost 1
//!   ＜Retaliation＞
//!   [When Digivolving] ＜Draw 1＞ and trash 1 card in your hand. Then, if [HippoGryphonmon] is in this
//!     Digimon's digivolution cards, this Digimon may digivolve into [Murmukusmon] in the hand for a
//!     digivolution cost of 2, ignoring its digivolution requirements.
//! [Inherited] ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it
//!   battled.)
//! [Security] (none)

use crate::card_query::catalog::bt17_063 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_063::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt17_063::DRAW_TRASH_PROMPT;

/// Whether [HippoGryphonmon] is among THIS Digimon's digivolution cards (the under-cards, below top).
fn hippo_under(ctx: &Ctx, me: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&me) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| query::NAME_EXACT_HIPPOGRYPHONMON.matches(&d))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // ＜Draw 1＞ is step 1; the trash then picks out of the hand it produced (§3-1-2-2-1: the deck
    // is private, so the card the draw is about to take is not a candidate before it arrives).
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        move |ctx, _applied| {
            let p = ctx.controller;
            let hand: Vec<CardId> = ctx.game.own_hand().to_vec();
            if hand.is_empty() {
                return then_digivolve_into_murmukusmon(ctx, me);
            }
            let pick = ctx
                .pick_from_cards_prompt(hand, 1, 1, &DRAW_TRASH_PROMPT)?
                .first()
                .copied()
                .unwrap_or(0);
            let trash = vec![Op::TrashFromHand {
                player: p,
                indices: vec![pick],
            }];
            Ok(Outcome::then_sequence(trash, move |ctx, _applied| {
                then_digivolve_into_murmukusmon(ctx, me)
            }))
        },
    ))
}

/// "Then, if [HippoGryphonmon] is in this Digimon's digivolution cards, this Digimon may digivolve
/// into [Murmukusmon] in your hand for cost 2, ignoring its requirements." — the hand is read AFTER
/// the draw and the trash (§15-8-3-7), so the indices are the real ones and a [Murmukusmon] that was
/// just trashed is simply gone.
fn then_digivolve_into_murmukusmon(ctx: &Ctx, me: Iid) -> RunResult {
    if !hippo_under(ctx, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt17_063::IGNORE_ALL.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| query::NAME_EXACT_2.matches(&d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands
        .iter()
        .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
        .collect();
    let Some(&hand_index) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_PICK)?
        .first()
        .and_then(|&pos| cands.get(pos))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target: me,
        hand_index,
        payment: Payment::Specified(2),
        requirements: crate::effect_evolution::catalog::bt17_063::IGNORE_ALL.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-063",
    name: "ダルクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [HippoGryphonmon]: Cost 1 (bare bracket = exact name).
        DigivolveReq {
            name_exact: Some("ヒポグリフォモン"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANGEL],
    properties: &[Property::Retaliation],
    effect_texts: &[EffectText {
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
            "[When Digivolving] ＜Draw 1＞ and trash 1 card in your hand. Then, if [HippoGryphonmon] is in this Digimon's digivolution cards, this Digimon may digivolve into [Murmukusmon] in the hand for a digivolution cost of 2, ignoring its digivolution requirements.",
            "【進化時】≪1ドロー≫し、自分の手札を1枚破棄する。その後、このデジモンの進化元に「ヒポグリフォモン」があるなら、このデジモンを手札の「ムルムクスモン」に進化条件を無視して進化コスト2で進化できる。",
            "【進化時】《1抽》、並廢除我方手牌1張。之後，若此數碼寶貝的進化元中有「仙鷹獸」，此數碼寶貝可無視進化條件耗費進化消耗值2進化成手牌中的「梅路梅克斯獸」。",
            "【进化时】《抽1张卡》，并丢弃我方的1张手牌。此后，若此数码宝贝的进化源中存在“骏鹰兽”，则可以无视进化条件支付2费用将此数码宝贝进化成手牌中的“毛莫兽”。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HIPPO: CardDef = CardDef {
        number: "T-HIP",
        name: "ヒポグリフォモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static MURMUKUSMON: CardDef = CardDef {
        number: "T-MUR",
        name: "ムルムクスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] with HippoGryphonmon under → after draw/trash, digivolve into hand Murmukusmon.
    #[test]
    fn when_digivolving_draws_and_digivolves_into_murmukusmon() {
        let reg = Registry::new(vec![&CARD, &HIPPO, &MURMUKUSMON, &SRC3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        // The carrier: HippoGryphonmon as a digivolution card under a Lv3 source.
        g.players[0].battle.push(inst(1, &["T-HIP", "T-S3"]));
        // T-MUR placed AFTER a filler so the trash-1 pick (index 0) discards the filler, not Murmukusmon.
        g.players[0].hand = vec!["BT17-063".into(), "T-FILL".into(), "T-MUR".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // Trash-1-in-hand pick + the Murmukusmon pick: pick index 0 (which is the right card
                // in each case — the candidate lists are filtered).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-MUR"),
            "Darcmon digivolved into [Murmukusmon] (HippoGryphonmon under, cost 2 ignore reqs)"
        );
    }

    // Inherited ＜Retaliation＞ granted to the carrier while Darcmon is a digivolution card.
    #[test]
    fn inherited_grants_retaliation() {
        let reg = Registry::new(vec![&CARD, &HIPPO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT17-063", "T-HIP"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }

    // §3-1-2-2-1 / §3-2-2 (A−): both halves read the hand ＜Draw 1＞ produced. Empty hand, a
    // [Murmukusmon] on top of the deck, [HippoGryphonmon] underneath → nothing to trash and nothing
    // to digivolve into: neither pick reaches into the deck.
    #[test]
    fn neither_pick_reaches_into_the_deck() {
        let reg = Registry::new(vec![&CARD, &HIPPO, &MURMUKUSMON]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["T-HIP", "BT17-063"]));
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-MUR".into()];
        let answers = [Answer::Indices(vec![0])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT17-063".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            when_digivolving(&ctx).expect("no pause")
        else {
            panic!("expected the two-step draw-then-trash shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 1 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "an empty hand has nothing to trash and no [Murmukusmon] to digivolve into"
        );
    }
}

//! BT17-053 Keramon（ケラモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / Rookie / Unknown / [Unidentified].
//! Digivolve: Black Lv.2: Cost 0.
//! [Effect] [Opponent's Turn] When an opponent's Digimon is played or digivolves, if it is level 5 or
//!   higher, this Digimon may digivolve into [Infermon] in the hand, ignoring digivolution conditions
//!   and without paying the cost.
//! [Inherited] [On Deletion] If this Digimon had the [Unidentified] trait, you may play 1 [Diaboromon]
//!   Token without paying the cost. (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)
//! [Security] (none)

use crate::card_query::catalog::bt17_053 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_053::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt17_053::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt17_053::TOKEN_GATE;

/// Shared `[Opponent's Turn]` body: if the entering OPPONENT Digimon (`entered_iid`, owned by
/// `entered_owner`) is Lv≥5, optionally digivolve THIS Keramon into a hand [Infermon] (reqs ignored, free).
fn try_digivolve_into_infermon(ctx: &ActivationCtx, qualifies: bool) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "[Opponent's Turn]" — only on the opponent's turn (the controller is the non-turn player).
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if !qualifies {
        return Ok(Outcome::Nothing);
    }
    // The hand [Infermon] candidates.
    let cands = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt17_053::IGNORE_ALL.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| query::NAME_EXACT_INFERMON.matches(&d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt17_053::IGNORE_ALL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn on_opp_played(ctx: &ActivationCtx) -> RunResult {
    let qualifies = ctx.event.digimon_plays().any(|play| {
        play.player != ctx.controller
            && top_card_def(ctx.game, ctx.registry, play.iid.clone())
                .map_or(CardNumber::ABSENT, |d| d.effective_level())
                .matches(|level| level >= 5)
    });
    try_digivolve_into_infermon(ctx, qualifies)
}

fn on_opp_digivolved(ctx: &ActivationCtx) -> RunResult {
    let Event::OpponentDigivolvedOrStackAddedTo { digimon, owner } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    try_digivolve_into_infermon(
        ctx,
        owner != ctx.controller && ctx.level(&digimon).matches(|level| level >= 5),
    )
}

fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    let had_unidentified = ctx
        .acting_card_facts()
        .is_some_and(|facts| facts.matches_trait(&query::TRAIT_EXACT_2));
    if !had_unidentified {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&TOKEN_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: "BT2-Diaboromon-Token".into(),
        count: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-053",
    name: "ケラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Unknown,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If this Digimon had the [Unidentified] trait, you may play 1 [Diaboromon] Token without paying the cost. (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)",
                "【消滅時】このデジモンが特徴に「種族不明」を持っていたなら、「ディアボロモン」（デジモン・14コスト・Lv.6・白・究極体・不明・種族不明・DP3000）のトークン1体をコストを支払わずに登場できる。",
                "【消滅時】若此數碼寶貝擁有「種族不明」特徵，使1隻「超惡魔獸」（數碼寶貝・14消耗值・Lv.6・白・究極體・不明・種族不明・DP3000）的指示物不需耗費消耗值即可登場。",
                "【消灭时】若此数码宝贝拥有“种族不明”特征，则可以不支付费用登场1只“超恶魔兽”（数码宝贝·费用14·Lv.6·白色·究极体·不明·种族不明·DP3000）的替代卡。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When an opponent's Digimon is played or digivolves, if it is level 5 or higher, this Digimon may digivolve into [Infermon] in the hand, ignoring digivolution conditions and without paying the cost.",
                "【相手のターン】相手のデジモンが登場/進化したとき、そのデジモンがLv.5以上なら、このデジモンを手札の「インフェルモン」に進化条件を無視してコストを支払わずに進化できる。",
                "【對方回合】對方數碼寶貝登場/進化時，若該數碼寶貝為Lv.5以上，此數碼寶貝可無視進化條件，不需耗費消耗值即可進化成手牌中的「地獄使者獸」。",
                "【对方的回合】当对方的数码宝贝登场/进化时，若该数码宝贝为Lv.5或更高等级，则可以将此数码宝贝无视进化条件且不支付费用进化成手牌中的“地狱使者兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_opp_played(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentDigivolvesOrStackAdded,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_opp_digivolved(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static INFERMON: CardDef = CardDef {
        number: "T-INF",
        name: "インフェルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn]: opponent plays a Lv5 Digimon → Keramon digivolves into hand [Infermon] free.
    #[test]
    fn opp_plays_lv5_keramon_digivolves_into_infermon() {
        let reg = Registry::new(vec![&CARD, &INFERMON, &OPP5]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (Keramon's controller is p0)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -10; // p1 has 10 memory to pay the ordinary play cost.
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT17-053"]));
        g.players[0].hand = vec!["T-INF".into()];
        g.players[1].hand = vec!["T-OPP5".into()];
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::PlayFromHand { player: 1, idx: 0 })
        );
        let mut e = Engine::new(g, &reg);
        // The opponent (p1) plays their Lv5 Digimon.
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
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
        assert_eq!(c.memory, -3, "the opponent really paid the play cost");
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OPP5"))
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-INF"),
            "Keramon digivolved into [Infermon] from hand (free, reqs ignored)"
        );
    }

    // box1 [Opponent's Turn] `When::WhenOpponentDigivolvesOrStackAdded`: opponent DIGIVOLVES into a
    // Lv5 Digimon → Keramon digivolves into hand [Infermon] free.
    #[test]
    fn opp_digivolves_into_lv5_keramon_digivolves_into_infermon() {
        static OPP_SRC4: CardDef = CardDef {
            number: "T-OS4",
            name: "Oppsrc4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        static OPP5_DIGIVOLVE: CardDef = CardDef {
            number: "T-OPP5D",
            name: "Opp5Dmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(7),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(4),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &INFERMON, &OPP_SRC4, &OPP5_DIGIVOLVE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -6; // p1's side (plenty to pay the digivolve)
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT17-053"]));
        g.players[0].hand = vec!["T-INF".into()];
        g.players[1].battle.push(inst(2, &["T-OS4"]));
        g.players[1].hand = vec!["T-OPP5D".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 1,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-INF"),
            "Keramon digivolved into [Infermon] from hand off the opponent's digivolve"
        );
    }

    // [Opponent's Turn]: opponent plays a Lv4 Digimon → no trigger (below Lv5).
    #[test]
    fn opp_plays_lv4_no_trigger() {
        let reg = Registry::new(vec![&CARD, &INFERMON, &OPP4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -10; // p1 has 10 memory to pay the ordinary play cost.
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT17-053"]));
        g.players[0].hand = vec!["T-INF".into()];
        g.players[1].hand = vec!["T-OPP4".into()];
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::PlayFromHand { player: 1, idx: 0 })
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, -6, "the opponent really paid the play cost");
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OPP4"))
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT17-053"),
            "no digivolve below Lv5"
        );
    }

    // Inherited [On Deletion]: Keramon (had [Unidentified]) deleted → may play a Diaboromon Token.
    // Drive a REAL deletion via an opponent attack on the buried carrier, then answer the token gate.
    #[test]
    fn inherited_on_deletion_plays_token() {
        // "this Digimon had the [Unidentified] trait" reads the DELETED Digimon's top traits
        // (BT17-005 convention): the carrier (the deleted top, with Keramon's inherited box beneath)
        // must itself carry [Unidentified] for the inherited [On Deletion] to fire.
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::UNIDENTIFIED],
            ..CardDef::EMPTY
        };
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &CARRIER,
            &ATTACKER,
            &crate::cards::card_bt2_diaboromon_token::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks and deletes p0's carrier (Keramon buried under it)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        // Keramon buried under a carrier → its inherited [On Deletion] is live for p0.
        g.players[0].battle.push(inst(1, &["BT17-053", "T-CAR"]));
        g.players[0].battle.last_mut().expect("carrier").suspended = true; // legal attack target
        g.players[1].battle.push(inst(2, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT17-053"),
            "Keramon went to the trash on deletion"
        );
        // The inherited [On Deletion] (had [Unidentified]) played a Diaboromon Token for free.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT2-Diaboromon-Token")),
            "a [Diaboromon] Token was played on deletion (Unidentified)"
        );
    }
}

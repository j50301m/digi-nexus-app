//! EX6-043 Diaboromon（ディアボロモン） — Digimon / Black / Lv.6 / DP 11000 / play 11 / Mega / Unknown / [Unidentified].
//! Digivolve: Black Lv.5: Cost 3.
//! [Effect]
//!   [Start of Your Main Phase] [When Digivolving] You may play 1 [Diaboromon] Token without paying
//!     the cost. (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)
//!   [All Turns] [Once Per Turn] When an opponent's Digimon is played, you may activate 1 of this
//!     Digimon's [When Digivolving] effects.
//!   [All Turns] All of your other Digimon with [Diaboromon] in their names gain ＜Jamming＞ and
//!     ＜Blocker＞.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3769 excludes an under-card's NON-inherited printed [When Digivolving] text.
//!   Select this Digimon's actually held effects, not every printed box beneath it.

use crate::card_query::catalog::ex6_043 as query;
use crate::cards::prelude::*;

/// The [Diaboromon] token registry key (`cards/EX6/EX6_DiaboromonToken.rs`).
const DIABOROMON_TOKEN: &str = "EX6-DiaboromonToken";

use crate::decision::prompt::catalog::ex6_043::ACTIVATE_BOX_GATE;
use crate::decision::prompt::catalog::ex6_043::PLAY_TOKEN_GATE;

/// `[Start of Your Main Phase]/[When Digivolving]`: optionally play 1 [Diaboromon] Token free. Also
/// one of the boxes the `[All Turns]` invocation can reach.
fn play_diaboromon_token(ctx: &ActivationCtx) -> RunResult {
    if ctx.registry.get(DIABOROMON_TOKEN).is_none() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&PLAY_TOKEN_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: DIABOROMON_TOKEN.to_string(),
        count: 1,
    }]))
}

/// `[All Turns][Once Per Turn]`: when an OPPONENT's Digimon is played, optionally activate 1 of this
/// Digimon's held [When Digivolving] effects (Q3769 excludes unheld printed under-card text).
fn on_opp_digimon_played(ctx: &ActivationCtx) -> RunResult {
    if !ctx.event.digimon_plays().any(|play| {
        let CardPlayFacts { player, .. } = play.receipt();
        if *player == ctx.controller {
            return false; // "when an OPPONENT's Digimon is played"
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&ACTIVATE_BOX_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ActivateEffectBox {
        target_iid: me,
        invocation: EffectInvocation {
            as_this_effect: None,

            all_boxes: false,
            under_card: None,
            optional: false,
        },
        when: When::WhenDigivolving,
        include_under: false, // Held effects; no borrowing of unheld under-card text.
        only_bottom: false,
        only_top_under: false,
    }]))
}

/// `[All Turns]` `Scope::YourOtherMatching`: your OTHER [Diaboromon]-name Digimon gain ＜Jamming＞ +
/// ＜Blocker＞.
fn diaboromon_named(d: &FieldCard<'_>) -> bool {
    d.matches_name(&query::NAME_CONTAINS_DIABOROMON)
}

pub static CARD: CardDef = CardDef {
    number: "EX6-043",
    name: "ディアボロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Unknown,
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
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [When Digivolving]",
                "【自分のメインフェイズ開始時】【進化時】",
                "【我方主要階段開始時】【進化時】",
                "【我方的主要阶段开始时】【进化时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [When Digivolving] You may play 1 [Diaboromon] Token without paying the cost. (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)",
                "【自分のメインフェイズ開始時】【進化時】「ディアボロモン」（デジモン・14コスト・Lv.6・白・究極体・不明・種族不明・DP3000）のトークン1体をコストを支払わずに登場できる。",
                "【我方主要階段開始時】【進化時】使1隻「超惡魔獸」（數碼寶貝・14消耗值・Lv.6・白・究極體・不明・種族不明・DP3000）的指示物不需耗費消耗值即可登場。",
                "【我方的主要阶段开始时】【进化时】可以不支付费用登场1只“超恶魔兽”（数码宝贝·费用14·Lv.6·白色·究极体·不明·种族不明·DP3000）的替代卡。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When an opponent's Digimon is played, you may activate 1 of this Digimon's [When Digivolving] effects.",
                "【お互いのターン】[ターンに1回]相手のデジモンが登場したとき、このデジモンの【進化時】効果1つを発揮できる。",
                "【雙方回合】［每回合1次］對方的數碼寶貝登場時，可以發揮此數碼寶貝1項【進化時】的效果。",
                "【双方的回合】[每回合1次]当对方的数码宝贝登场时，可以发动此数码宝贝的1个【进化时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_diaboromon_token(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_diaboromon_token(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opp_digimon_played(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourOtherMatching(diaboromon_named),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Keyword(Property::Jamming),
                Modifier::Keyword(Property::Blocker),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_ex6_diaboromontoken::CARD as TOKEN;

    // A Black Lv.5 digivolve base into Diaboromon.
    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "インフェルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // Another [Diaboromon]-name Digimon (the board-grant recipient).
    static OTHER_DIABO: CardDef = CardDef {
        number: "T-DIA2",
        name: "ディアボロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A non-Diaboromon friendly (must NOT get the grant).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An opponent Digimon to play (drives the [All Turns] opponent-play activate).
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0), // play for free (memory-permitting) so the play is trivial
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // [Start of Your Main Phase] (effect index 0): the same optional token play fires at the phase
    // change.
    #[test]
    fn start_of_main_plays_token() {
        let reg = Registry::new(vec![&CARD, &TOKEN, &BASE5]);
        let mut g = base();
        g.phase = Phase::Breeding; // AdvancePhase → Main fires [Start of Your Main Phase]
        g.players[0].battle.push(inst(1, &["EX6-043"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[Answer::Bool(true)]);
        let c = e.committed();
        assert_eq!(c.phase, Phase::Main);
        assert!(
            c.players[0].battle.len() >= 2,
            "the [Diaboromon] Token entered the battle area"
        );
    }

    // [When Digivolving]: optionally play a [Diaboromon] Token free.
    #[test]
    fn when_digivolving_plays_token() {
        let reg = Registry::new(vec![&CARD, &TOKEN, &BASE5]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-B5"]));
        g.players[0].hand = vec!["EX6-043".into()];
        g.players[0].deck = vec!["T-B5".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // yes to the token play
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some(DIABOROMON_TOKEN)),
            "a [Diaboromon] Token was played on [When Digivolving]"
        );
    }

    // [All Turns][Once Per Turn]: when an OPPONENT plays a Digimon, activate Diaboromon's own
    // [When Digivolving] box → a [Diaboromon] Token is played.
    #[test]
    fn opponent_play_activates_when_digivolving_box() {
        let reg = Registry::new(vec![&CARD, &TOKEN, &OPP]);
        let mut g = base();
        g.turn = 1; // opponent (p1) is the turn player, so p1 plays a Digimon
        g.memory = 0; // p1's turn: neutral memory (the played Digimon costs 0)
        // Diaboromon is p0's field Digimon (the reactor).
        g.players[0].battle.push(inst(1, &["EX6-043"]));
        // p1 plays a Digimon from hand (cost 0).
        g.players[1].hand = vec!["T-OPP".into()];
        let tokens_before = g.players[0]
            .battle
            .iter()
            .filter(|i| i.stack_top().map(String::as_str) == Some(DIABOROMON_TOKEN))
            .count();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // activate box + play token
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let tokens_after = c.players[0]
            .battle
            .iter()
            .filter(|i| i.stack_top().map(String::as_str) == Some(DIABOROMON_TOKEN))
            .count();
        assert_eq!(
            tokens_after,
            tokens_before + 1,
            "the opponent's Digimon play activated Diaboromon's [When Digivolving] box (played a token)"
        );
    }

    // [All Turns] board grant: OTHER [Diaboromon]-name Digimon gain ＜Jamming＞ + ＜Blocker＞; a
    // non-Diaboromon friendly and Diaboromon itself do not.
    #[test]
    fn board_grant_jamming_blocker_to_other_diaboromon() {
        let reg = Registry::new(vec![&CARD, &OTHER_DIABO, &PLAIN, &TOKEN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX6-043"])); // source
        g.players[0].battle.push(inst(2, &["T-DIA2"])); // other [Diaboromon] → gets the grant
        g.players[0].battle.push(inst(3, &["T-PLAIN"])); // non-Diaboromon → no grant
        // The other [Diaboromon] gains ＜Jamming＞ + ＜Blocker＞.
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Jamming),
            "other [Diaboromon] gains ＜Jamming＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "other [Diaboromon] gains ＜Blocker＞"
        );
        // A non-Diaboromon friendly does not.
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Jamming),
            "non-Diaboromon does not gain ＜Jamming＞"
        );
        // §1 "other" — Diaboromon itself does NOT self-grant.
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "Diaboromon does not grant to itself"
        );
    }
}

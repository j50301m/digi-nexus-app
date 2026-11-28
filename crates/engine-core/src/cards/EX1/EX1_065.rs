//! EX1-065 Diaboromon（ディアボロモン） — Digimon / White / Lv.6 / DP 11000 / play 12 /
//!   digivolve Black 3 from Lv.5 / Mega / Unknown attribute / [Unidentified].
//! [Effect]
//!   [Security] At the end of the battle, you may play 1 [Diaboromon] Token without paying its memory
//!     cost. (Diaboromon Tokens are level 6 white Digimon with a memory cost of 14, 3000 DP, and
//!     Mega/Unknown/Unidentified traits.)
//!   [Opponent's Turn] All of your [Diaboromon] gain ＜Blocker＞. (When an opponent's Digimon attacks,
//!     you may suspend this Digimon to force the opponent to attack it instead.)
//! [Inherited] (none)
//! [Security] (see the [Security] box above)
//!
//! Q&A references: Q3251, Q3252, Q3253.

use crate::card_query::catalog::ex1_065 as query;
use crate::cards::prelude::*;

/// The [Diaboromon] Token's registry key (the EX1_DiaboromonToken card file).
const DIABOROMON_TOKEN: &str = "EX1-DiaboromonToken";

use crate::decision::prompt::catalog::ex1_065::TOKEN_GATE;

/// "[Diaboromon]" — a Digimon named [Diaboromon] (alias-aware; the Token is named exactly "Diaboromon").
fn is_diaboromon(d: &FieldCard<'_>) -> bool {
    d.matches_name(&query::NAME_EXACT_DIABOROMON)
}
/// `[Security]` at the end of the battle: you may play 1 [Diaboromon] Token for free.
fn security_play_token(ctx: &ActivationCtx) -> RunResult {
    if ctx.registry.get(DIABOROMON_TOKEN).is_none() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&TOKEN_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: DIABOROMON_TOKEN.to_string(),
        count: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-065",
    name: "ディアボロモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Unknown,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    effect_texts: &[EffectText {
        passive: &[],
        id: "security-box",
        registrations: &[0],
        section: EffectSection::Security,
        heading: Some(PromptText::new(
            "[Security]",
            "【セキュリティ】",
            "【安全區】",
            "【安防】",
        )),
        text: PromptText::new(
            "[Security] At the end of the battle, you may play 1 [Diaboromon] Token without paying its memory cost. (Diaboromon Tokens are level 6 white Digimon with a memory cost of 14, 3000 DP, and Mega/Unknown/Unidentified traits.)",
            "【セキュリティ】バトル終了時、「ディアボロモン」（デジモン・14コスト・Lv.6・白・究極体・不明・種族不明・DP3000）のトークン1体をコストを支払わずに登場できる。",
            "【安全區】對戰結束時，使1隻「超惡魔獸」（數碼寶貝・14消耗值・Lv.6・白・究極體・不明・種族不明・DP3000）的指示物不需耗費消耗值即可登場。",
            "【安防】当战斗结束时，可以不支付费用登场1只“超恶魔兽”（数码宝贝·费用14·Lv.6·白·究极体·不明·种族不明·DP3000）的替代卡。",
        ),
    }],
    effects: &[Effect::new(
        When::SecurityEndOfBattle,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| security_play_token(ctx),
        },
    )],
    // [Opponent's Turn] All of your [Diaboromon] gain ＜Blocker＞ — a board-wide keyword grant to your
    // matching-name Digimon (incl. the source and any [Diaboromon] Token), live on the opponent's turn.
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(is_diaboromon),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_ex1_diaboromontoken::CARD as TOKEN;

    // A strong attacker so the flipped Diaboromon (11000 SD) can lose the §13-1-8-3 security battle and
    // its end-of-battle [Security] effect still fires (Q3252).
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Security]: p0 attacks p1's security with Diaboromon on top; the flip → battle → end-of-battle
    // [Security] plays a [Diaboromon] Token onto p1's (the defender's) field, even though Diaboromon
    // loses the security battle (Q3252).
    #[test]
    fn security_end_of_battle_plays_token() {
        let reg = Registry::new(vec![&CARD, &TOKEN, &ATK, &FILL]);
        let mut g = Game::new();
        g.turn = 0; // p0 attacks p1's security
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-ATK"])); // 15000 checker
        // p1's security: Diaboromon on TOP (checked first), then a filler.
        g.players[1].security = vec!["T-FILL".into(), "EX1-065".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play the Token
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX1-DiaboromonToken")),
            "the defender played a [Diaboromon] Token off the end-of-battle [Security] effect"
        );
    }

    // [Security] declined: answering "no" plays no Token.
    #[test]
    fn security_end_of_battle_declined_plays_no_token() {
        let reg = Registry::new(vec![&CARD, &TOKEN, &ATK, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-ATK"]));
        g.players[1].security = vec!["T-FILL".into(), "EX1-065".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX1-DiaboromonToken")),
            "declining the [Security] gate plays no Token"
        );
    }

    // [Opponent's Turn]: on the opponent's turn, every [Diaboromon] on the controller's side — the
    // source itself AND a [Diaboromon] Token — gains ＜Blocker＞. On the controller's OWN turn the grant
    // is inactive.
    #[test]
    fn opponent_turn_grants_blocker_to_all_diaboromon_incl_token() {
        let reg = Registry::new(vec![&CARD, &TOKEN, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn → the opponent's turn for p0's Diaboromon
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX1-065"]));
        g.players[0].battle.push(inst(2, &["EX1-DiaboromonToken"]));
        g.players[0].battle.push(inst(3, &["T-FILL"])); // a non-Diaboromon: never granted
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "the Diaboromon source gains ＜Blocker＞ on the opponent's turn"
        );
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "the [Diaboromon] Token gains ＜Blocker＞ (it is named [Diaboromon])"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Blocker),
            "a non-[Diaboromon] Digimon does NOT gain ＜Blocker＞"
        );
        // On the controller's OWN turn the [Opponent's Turn] grant is off.
        g.turn = 0;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "the grant is inactive on the controller's own turn"
        );
        assert!(!crate::has_keyword(&g, &reg, 2, Property::Blocker));
    }
}

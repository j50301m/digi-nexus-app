//! BT5-096 Supreme Cannon（ガルルキャノン） — Blue Option, play cost 3.
//! Effect: [Main] Return all of your opponent's Digimon with 3000 DP or less to their owners' hands.
//!           If you have a Digimon in play with [Garurumon] or [Omnimon] in its name, return all of
//!           your opponent's Digimon with 5000 DP or less to their owners' hands instead. Trash all
//!           of the digivolution cards of those Digimon.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - the `[Main]` body (shared with `[Security]`): the DP threshold is 5000 if you control a Digimon
//!   whose name contains [Garurumon] or [Omnimon], else 3000. Return ALL opponent Digimon at-or-below
//!   the threshold to hand (`Op::ReturnToHand` per iid). §4-7-8: a bounce auto-trashes the returned
//!   Digimon's digivolution cards, which is exactly "Trash all of the digivolution cards of those
//!   Digimon" — no separate op needed.

use crate::card_query::catalog::bt5_096 as query;
use crate::cards::prelude::*;

fn garurumon_or_omnimon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_GARURUMON) || d.matches_name(&query::NAME_CONTAINS_OMNIMON)
}

fn main_body(ctx: &Ctx) -> RunResult {
    let boosted = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| garurumon_or_omnimon(&d))
        });
    let threshold = if boosted { 5000 } else { 3000 };
    let targets = ctx.all_digimons(Filter::opponent_digimon().max_dp(threshold));
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(
        Simultaneous::ReturnToHand { targets }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-096",
    name: "ガルルキャノン",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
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
                "[Main] Return all of your opponent's Digimon with 3000 DP or less to their owners' hands. If you have a Digimon in play with [Garurumon] or [Omnimon] in its name, return all of your opponent's Digimon with 5000 DP or less to their owners' hands instead. Trash all of the digivolution cards of those Digimon.",
                "【メイン】DP3000以下の相手のデジモン全てを手札に戻す。名称に「ガルルモン」か「オメガモン」を含む自分のデジモンがいるとき、代わりにDP5000以下の相手のデジモン全てを手札に戻す。そのデジモンの持つ進化元は破棄する。",
                "【主要】將對方DP值3000以下的數碼寶貝全數放回手牌。場上存在我方名稱含有「加魯魯獸」或「奧米加獸」的數碼寶貝時，則將對方DP值5000以下的數碼寶貝全數放回手牌。廢除該數碼寶貝所持有的進化元。",
                "【主要】将对方所有DP不高于3000的数码宝贝放回到其手牌中。当我方场上存在名称中包含“加鲁鲁兽”或“奥米加兽”的数码宝贝时，则效果改为将对方所有DP不高于5000的数码宝贝放回到其手牌中。丢弃那些数码宝贝的所有进化源。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GARURU: CardDef = CardDef {
        number: "T-GAR",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MID: CardDef = CardDef {
        number: "T-MID",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A plain BLUE Digimon on your field to satisfy the Option's §4-22 colour requirement (its name
    // has no [Garurumon]/[Omnimon], so it does NOT raise the threshold).
    static BLUE_SRC: CardDef = CardDef {
        number: "T-BSRC",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }
    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // base: returns all ≤3000; a 5000 stays. The digivolution cards of the returned are trashed.
    #[test]
    fn base_returns_3000_and_trashes_digivolution() {
        let reg = Registry::new(vec![&CARD, &SMALL, &MID, &BLUE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(on_field(1, "T-BSRC")); // §4-22 blue source (not Garurumon/Omnimon)
        g.players[0].hand = vec!["BT5-096".into()];
        g.players[1].battle.push(stack_of(10, &["T-SM", "T-SM"])); // 3000 top, 1 digivolution card
        g.players[1].battle.push(on_field(11, "T-MID")); // 5000 (stays at base)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤3000 returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "5000 stays"
        );
        // The top went to hand; the under-card was trashed (§4-7-8).
        assert!(c.players[1].hand.iter().any(|x| x == "T-SM"));
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-SM"),
            "digivolution card trashed"
        );
    }

    // box #1 [Security]: activates the [Main] body from a security check — returns an ≤3000
    // opponent (base threshold) to hand.
    #[test]
    fn security_activates_main_body() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 30;
        g.players[1].battle.push(on_field(1, "T-SM")); // the attacker (also the ≤3000 target)
        g.players[0].security = vec!["BT5-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the ≤3000 attacker was returned by the security-triggered [Main] body"
        );
        assert!(c.players[1].hand.iter().any(|x| x == "T-SM"));
    }

    // boosted: a Garurumon raises the threshold to 5000.
    #[test]
    fn boosted_returns_5000() {
        let reg = Registry::new(vec![&CARD, &GARURU, &MID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(on_field(1, "T-GAR")); // a Garurumon in play
        g.players[0].hand = vec!["BT5-096".into()];
        g.players[1].battle.push(on_field(11, "T-MID")); // 5000 (now returned)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "5000 returned (boosted)"
        );
    }
}

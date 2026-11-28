//! BT4-105 Tactical Retreat!（戦術的後退！！） — Yellow Option, play cost 1.
//! Effect: [Main] Place 1 of your Digimon on top of your security stack face down. Trash all of the
//!         digivolution cards of that Digimon.
//! Inherited: (none)
//! Security: [Security] Trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of
//!           your security stack.)
//!
//! - effect[0] `[Main]` (`ActiveAt::Hand`): place 1 of YOUR Digimon face down on TOP of your
//!   security stack (`Op::FieldToSecurity { top: true }`). §4-7-8: the placed Digimon's digivolution
//!   and link cards are trashed by the same op (no extra trash op needed). Q1269: this is a PLACE,
//!   not a deletion — no `[On Deletion]` fires. Q1271/Q1272: a token chosen is removed from the game
//!   (not placed) — handled by the shared `FieldToSecurity` op.
//! - effect[1] `[Security]`: ＜Recovery +1 (Deck)＞ → `Op::ToSecurityFromDeck { n: 1 }`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_105::PLACE_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT4-105",
    name: "戦術的後退！！",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(1),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
                "【セキュリティ】≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）",
                "【安全區】《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）",
                "【安防】《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）",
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
                "[Main] Place 1 of your Digimon on top of your security stack face down. Trash all of the digivolution cards of that Digimon.",
                "【メイン】自分のデジモン1体を自分のセキュリティの上に裏向きで置く。そのデジモンの持つ進化元は破棄する。",
                "【主要】將我方1隻數碼寶貝的背面朝上放置在我方安全區上。廢除該數碼寶貝持有的進化元卡。",
                "【主要】将我方1只数码宝贝正面朝下置于我方安防区的最上方。丢弃该数码宝贝的所有进化源。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(target) =
                    ctx.pick_digimon_prompt(Filter::your_digimon(), false, &PLACE_PICK)?
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::FieldToSecurity {
                    iid: target,
                    top: true,
                    face_up: false,
                }]))
            },
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YSRC: CardDef = CardDef {
        number: "T-YSRC",
        name: "Yellow Source",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TGT: CardDef = CardDef {
        number: "T-TGT",
        name: "ターゲットモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: place a friendly Digimon (with a digivolution card) face down on top of security; the
    // top card goes to security, the under-card is trashed (§4-7-8), nothing is deleted (Q1269).
    #[test]
    fn places_own_digimon_on_security_top() {
        let reg = Registry::new(vec![&CARD, &YSRC, &EGG, &TGT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT4-105".into()];
        g.players[0].battle.push(inst(1, &["T-YSRC"])); // yellow source (also a place candidate)
        g.players[0].battle.push(inst(2, &["T-EGG", "T-TGT"])); // top TGT over EGG
        g.players[0].security = vec!["T-YSRC".into()]; // one existing security card
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "placed off the field"
        );
        // The top card (TGT) is now the top of security (Vec tail = §13 check side).
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("T-TGT")
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-EGG"),
            "digivolution card trashed"
        );
    }

    // effect[1] [Security]: ＜Recovery +1 (Deck)＞ — the top deck card joins the security stack.
    #[test]
    fn security_recovery_plus_one_from_deck() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].deck = vec!["T-ATK".into()]; // the top card recovered to security
        g.players[0].security = vec!["BT4-105".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-ATK"),
            "the deck's top card joined the security stack (Recovery +1)"
        );
        assert!(c.players[0].deck.is_empty(), "the deck card was consumed");
    }
}

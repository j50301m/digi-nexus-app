//! BT2-050 Argomon（アルゴモン） — Green Digimon, Lv.6, DP 11000, play cost 12, Ultimate, [Mutant], Virus.
//! Digivolve: Green Lv.5: Cost 5.
//! Effect: ＜Digisorption -3＞ (When one of your Digimon digivolves into this card from your
//!         hand, you may suspend 1 of your Digimon to reduce the memory cost of the
//!         digivolution by 3.)
//!         [Your Turn] For each of your other suspended Digimon, this Digimon gains
//!         ＜Security Attack +1＞. (This Digimon checks 1 additional security card.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_050::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt2_050::SUSPEND_PICK;

fn digisorption_3(ctx: &IncomingDigivolutionCtx) -> RunResult {
    digisorption(ctx, 3, &SUSPEND_GATE, &SUSPEND_PICK)
}
pub static CARD: CardDef = CardDef {
    number: "BT2-050",
    name: "アルゴモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 5,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MUTANT],
    // M4: ＜Digisorption -3＞ detection icon (presence-only; behaviour = `WouldDigivolve`).
    properties: &[Property::Digisorption(-3)],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-r0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: None,
        text: PromptText::new(
            "＜Digisorption -3＞ (When one of your Digimon digivolves into this card from your hand, you may suspend 1 of your Digimon to reduce the memory cost of the digivolution by 3.)",
            "≪吸収進化-3≫（自分のデジモンが手札のこのカードに進化するとき、自分のデジモン1体をレストさせることで、支払う進化コストを-3する）",
            "《吸收進化-3》（將我方的數碼寶貝進化為手牌中這張卡片時，使我方1隻數碼寶貝休息，並耗費進化消耗值-3）",
            "《吸收进化-3》（当我方数码宝贝将要进化成手牌中的此卡牌时，可将我方的1只数码宝贝转换为休息状态，并使需支付的进化费用-3）",
        ),
    }],
    effects: &[Effect::hand_digivolution(IncomingDigivolutionBox {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| digisorption_3(ctx),
    })],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_battle(Side::Yours, |inst| {
                    Some(inst.iid()) != pctx.self_iid.clone()
                        && inst.suspended()
                        && top_card_def(pctx.game, pctx.registry, inst.iid())
                            .is_some_and(|d| d.is_digimon())
                })
                .nonzero()
            },
            grants: &[CountedModifier::SecurityAttack(1)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static G5: CardDef = CardDef {
        number: "T-G5",
        name: "Greenfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTHER",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &G5, &OTHER])
    }

    // [Your Turn] count-scaled ＜Security Attack +N＞: with 2 OTHER suspended own Digimon, this
    // card has ＜Security Attack +2＞ on its controller's turn; 0 on the opponent's turn.
    #[test]
    fn security_attack_scales_with_other_suspended_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT2-050"], false)); // self (excluded)
        g.players[0].battle.push(inst(2, &["T-OTHER"], true)); // suspended → +1
        g.players[0].battle.push(inst(3, &["T-OTHER"], true)); // suspended → +1
        g.players[0].battle.push(inst(4, &["T-OTHER"], false)); // unsuspended → +0
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.contains(&Modifier::Keyword(Property::SecurityAttack(2))),
            "two other suspended Digimon → ＜Security Attack +2＞ on your turn"
        );
        // On the opponent's turn the [Your Turn] grant is dormant.
        g.turn = 1;
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !mods
                .iter()
                .any(|m| matches!(m, Modifier::Keyword(Property::SecurityAttack(_)))),
            "[Your Turn] gate off on the opponent's turn"
        );
    }

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    /// Digivolve T-G5 (iid 1) into Argomon from hand, answering the ＜Digisorption -3＞ window
    /// with `script`; returns the committed board.
    fn digivolve_into_argomon(script: &[Answer]) -> Game {
        let reg = Registry::new(vec![&CARD, &G5, &OTHER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-G5"], false));
        g.players[0].battle.push(inst(2, &["T-OTHER"], false));
        g.players[0].hand = vec!["BT2-050".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            script,
        );
        e.committed().clone()
    }

    // ＜Digisorption -3＞: suspending another own Digimon cuts the cost-5 digivolution to 2.
    #[test]
    fn digisorption_suspends_to_reduce_the_digivolve_cost() {
        let c = digivolve_into_argomon(&[Answer::Bool(true), Answer::Iids(vec![2])]);
        assert_eq!(c.memory, 10 - 2, "cost 5 reduced by 3");
        let paid = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the suspended Digimon is still on the board");
        assert!(paid.suspended, "the ＜Digisorption＞ cost suspended it");
        let evolved = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved stack");
        assert_eq!(evolved.stack_top().map(String::as_str), Some("BT2-050"));
    }

    // Declining the gate pays the printed cost 5 and suspends nothing.
    #[test]
    fn declining_digisorption_pays_the_full_cost() {
        let c = digivolve_into_argomon(&[Answer::Bool(false)]);
        assert_eq!(c.memory, 10 - 5, "the printed digivolution cost");
        assert!(c.players[0].battle.iter().all(|i| !i.suspended));
    }

    // Self is excluded even when this card itself is suspended.
    #[test]
    fn self_does_not_count() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT2-050"], true)); // self suspended — not counted
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !mods
                .iter()
                .any(|m| matches!(m, Modifier::Keyword(Property::SecurityAttack(_)))),
            "no OTHER suspended Digimon → no grant"
        );
    }
}

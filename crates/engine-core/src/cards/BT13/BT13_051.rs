//! BT13-051 Mikemon（ミケモン） — Green Digimon / Lv.4 / DP 4000 / play 4 / digivolve: Green Lv.3 cost 2.
//! Traits: Beast · Form Champion · Attribute Data.
//! [Effect] [On Play] 1 of your Digimon gains ＜Piercing＞ for the turn.
//! [Inherited] [Your Turn] While this Digimon has [Beast], [Animal], or [Sovereign], other than
//!   [Sea Animal], in one of its traits or the [Royal Knight] trait, it gets +2000 DP.
//! [Security] (none)
//! Q&A: none. The inherited box is BT13-048 Salamon's persistent (a self-conditioned +2000 read on
//!   the CARRIER's traits, NOT Mikemon's own).

use crate::card_query::catalog::bt13_051 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_051::PIERCING_PICK;

fn on_play(ctx: &Ctx) -> RunResult {
    // "1 of your Digimon gains ＜Piercing＞ for the turn" — mandatory when a target exists.
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &PIERCING_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::Piercing,
        duration: Duration::ThisTurn,
    }]))
}

/// The inherited carrier-conditional +2000: while the CARRIER is 「特徴に「獣」を含むか特徴に
/// 「ロイヤルナイツ」を持つ」. "This Digimon's traits" = the traits of its TOP card (the form on the
/// field), NOT the buried digivolution cards — otherwise Mikemon's own 獣型 would self-satisfy the
/// condition under any carrier. Reads the static printed traits of the top card only — no
/// `effective_*` recursion into DP.
fn plus_2000_if_traits_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance()
        .and_then(|inst| top_card_def(pctx.game, pctx.registry, inst.iid()))
        .is_some_and(|d| {
            d.matches_trait(&query::PRINTED_1)
                || crate::card_query::catalog::bt13_051::TRAIT_EXACT_1.matches(&d)
        })
}

pub static CARD: CardDef = CardDef {
    number: "BT13-051",
    name: "ミケモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] 1 of your Digimon gains ＜Piercing＞ for the turn. (When this Digimon attacks and deletes an opponent's Digimon, it performs any security checks it normally would.)",
            "【登場時】このターンの間、自分のデジモン1体は≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）を得る。",
            "【登場時】此回合內，我方1隻數碼寶貝獲得《貫通》（此數碼寶貝進行攻擊的對戰階段消滅對方數碼寶貝時，在攻擊結束前將進行確認）。",
            "【登场时】本回合中，我方的1只数码宝贝获得《贯通》（当此数码宝贝进行攻击的战斗中仅有对方的数码宝贝被消灭时，在攻击结束前进行判定）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: plus_2000_if_traits_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Beast-trait carrier (so the inherited +2000 lands when Mikemon is buried under it).
    static BEAST_CARRIER: CardDef = CardDef {
        number: "T-BC",
        name: "Beastmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    // A non-matching carrier (no 「獣」 fragment, no ロイヤルナイツ).
    static PLAIN_CARRIER: CardDef = CardDef {
        number: "T-PC",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::VEGETATION],
        ..CardDef::EMPTY
    };
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: a chosen Digimon gains ＜Piercing＞ for the turn.
    #[test]
    fn on_play_grants_piercing() {
        let reg = Registry::new(vec![&CARD, &GREEN3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-G3"])); // an existing Digimon to receive ＜Piercing＞
        g.players[0].hand = vec!["BT13-051".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "the chosen Digimon gained ＜Piercing＞"
        );
    }

    // Inherited [Your Turn]: a Beast carrier with Mikemon buried under it gets +2000 on your turn.
    #[test]
    fn inherited_plus_2000_when_carrier_has_trait() {
        let reg = Registry::new(vec![&CARD, &BEAST_CARRIER, &PLAIN_CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        // Mikemon buried under a Beast carrier → +2000 on your turn.
        g.players[0].battle.push(inst(1, &["BT13-051", "T-BC"]));
        // Mikemon under a plain carrier → no +2000.
        g.players[0].battle.push(inst(2, &["BT13-051", "T-PC"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 9000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            9000,
            "Beast carrier 7000 + 2000"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            7000,
            "plain carrier — no bonus"
        );
        // Opponent's turn: the [Your Turn] grant lapses.
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "no bonus on the opponent's turn"
        );
    }
}

//! BT16-052 Hagurumon (X Antibody)（ハグルモンX抗体） — Digimon / Black / Lv.3 / DP 2000 / play 3 / Rookie / Virus /
//!   [Machine]/[X-Antibody].
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] [Hagurumon]: Cost 0
//!         [When Digivolving] You may play 1 [KoHagurumon] Token. (Digimon/Black/1000 DP/＜Blocker＞
//!           ＜Decoy (Black)＞ [Your Turn] This Digimon can't attack.)
//! Inherited: ＜Blocker＞
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_052::TOKEN_GATE;

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&TOKEN_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: "BT16-KoHagurumon".to_string(),
        count: 1,
    }]))
}
pub static CARD: CardDef = CardDef {
    number: "BT16-052",
    name: "ハグルモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::X_ANTIBODY],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Hagurumon]: Cost 0 — bare name, colour-agnostic.
        DigivolveReq {
            cost: 0,
            name_exact: Some("ハグルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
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
            "[When Digivolving] You may play 1 [KoHagurumon] Token. (Digimon/Black/1000 DP/＜Blocker＞＜Decoy (Black)＞ [Your Turn] This Digimon can't attack.)",
            "【進化時】「コハグルモン」（デジモン・黒・DP1000・≪ブロッカー≫≪デコイ《黒》≫【自分のターン】このデジモンはアタックできない。）のトークン1体を登場できる。",
            "【進化時】1隻「小齒輪獸」（數碼寶貝・黑・DP1000・《格擋》《誘餌《黑》》【我方回合】此數碼寶貝無法攻擊。）的指示物可以登場。",
            "【进化时】可以登场1张“小齿轮兽”（数码宝贝·黑色·DP1000·《阻挡者》≪诱饵《黑》≫【我方的回合】此数码宝贝无法攻击。）的替代卡。",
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
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt16_kohagurumon::CARD as KO_TOKEN;

    static BLACK2: CardDef = CardDef {
        number: "T-B2",
        name: "Black2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: digivolve a Black Lv.2 into Hagurumon X → gate yes → 1 [KoHagurumon] Token
    // enters the battle area (DP 1000, ＜Blocker＞).
    #[test]
    fn when_digivolving_plays_kohagurumon_token() {
        let reg = Registry::new(vec![&CARD, &BLACK2, &KO_TOKEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B2"])); // Black Lv.2 source
        g.players[0].hand = vec!["BT16-052".into()];
        g.players[0].deck = vec!["T-B2".into()]; // §8-1-3 draw
        let battle_before = g.players[0].battle.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // gate yes
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].battle.len(),
            battle_before + 1,
            "the [KoHagurumon] Token entered the battle area"
        );
        let tok = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT16-KoHagurumon"))
            .expect("token in play");
        assert!(
            crate::has_keyword(c, &reg, tok.iid, Property::Blocker),
            "token has ＜Blocker＞"
        );
    }

    // Declining the gate plays no token.
    #[test]
    fn declining_plays_no_token() {
        let reg = Registry::new(vec![&CARD, &BLACK2, &KO_TOKEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-B2"]));
        g.players[0].hand = vec!["BT16-052".into()];
        g.players[0].deck = vec!["T-B2".into()];
        let battle_before = g.players[0].battle.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(c.players[0].battle.len(), battle_before, "no token played");
    }

    // Inherited ＜Blocker＞: a buried Hagurumon X grants ＜Blocker＞ to its carrier.
    #[test]
    fn inherited_grants_blocker_to_carrier() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-052", "T-CAR"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "the carrier gained ＜Blocker＞ from the buried Hagurumon X"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Blocker);
    }
}

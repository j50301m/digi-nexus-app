//! EX6-067 Final Excalibur（ファイナルエクスキャリバー） — Option / Yellow / play cost 3.
//! [Effect]
//!   [Main] Unsuspend 1 of your Digimon with the [Angel], [Archangel] or [Three Great Angels] trait.
//!     If you have [Dominimon], unsuspend all of your Digimon with the [Angel], [Archangel] or
//!     [Three Great Angels] trait instead.
//! [Inherited] (none)
//! [Security] [Security] ＜Recovery +1 ≪Deck≫＞. Then, add this card to the hand.
//! (no official Q&A)
//!
//! References: §13-1-8-4.

use crate::card_query::catalog::ex6_067 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_067::UNSUSPEND_PICK;

/// A field Digimon whose effective traits contain [Angel], [Archangel] or [Three Great Angels].
fn is_angel_family(ctx: &Ctx, iid: Iid) -> bool {
    top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
        d.is_digimon()
            && (crate::card_query::catalog::ex6_067::TRAIT_EXACT_1.matches(&d)
                || crate::card_query::catalog::ex6_067::TRAIT_EXACT_2.matches(&d)
                || crate::card_query::catalog::ex6_067::TRAIT_EXACT_3.matches(&d))
    })
}

/// "you have [Dominimon]" — a battle-area Digimon named [Dominimon] on the controller's side.
fn has_dominimon(ctx: &Ctx) -> bool {
    ctx.all_digimons(Filter::your_digimon().matches_name(&query::NAME_EXACT_1))
        .into_iter()
        .next()
        .is_some()
}

fn main_unsuspend_angels(ctx: &Ctx) -> RunResult {
    let angels: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| is_angel_family(ctx, iid.clone()))
        .collect();
    if angels.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "If you have [Dominimon], unsuspend ALL … instead" — the Dominimon branch REPLACES the base
    // single unsuspend (the "instead"), so ALL Angel-family are unsuspended with no pick.
    if has_dominimon(ctx) {
        return Ok(Outcome::Sequence(
            Simultaneous::Unsuspend { targets: angels }.into_ops(),
        ));
    }
    // Base clause: "Unsuspend 1 …" — a labeled pick (mandatory, a target exists).
    let Some(iid) = ctx
        .pick_from_iids_prompt(angels, 1, 1, &UNSUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]))
}

/// `[Security]`: ＜Recovery +1 ≪Deck≫＞, then add this revealed card to the owner's hand.
fn security(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        },
        Op::ReturnThisSecurityCard,
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-067",
    name: "ファイナルエクスキャリバー",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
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
                "[Security] ＜Recovery +1 ≪Deck≫＞. Then, add this card to the hand.",
                "【セキュリティ】≪リカバリー+1《デッキ》≫。その後、このカードを手札に加える。",
                "【安全區】《復活+1《卡組》》。之後，將這張卡片加入手牌。",
                "【安防】《恢复+1〈卡组〉》。此后，此卡牌加入手牌。",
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
                "[Main] Unsuspend 1 of your Digimon with the [Angel], [Archangel] or [Three Great Angels] trait. If you have [Dominimon], unsuspend all of your Digimon with the [Angel], [Archangel] or [Three Great Angels] trait instead.",
                "【メイン】特徴に「天使型」/「大天使型」/「三大天使」を持つ自分のデジモン1体をアクティブにする。自分の「ドミニモン」がいるなら、代わりに特徴に「天使型」/「大天使型」/「三大天使」を持つ自分のデジモン全てをアクティブにする。",
                "【主要】將我方1隻擁有「天使型」/「大天使型」/「三大天使」特徵的數碼寶貝置為活動狀態。若場上存在我方的「主天使獸」，則替換成將我方擁有「天使型」/「大天使型」/「三大天使」特徵的數碼寶貝全數置為活動狀態。",
                "【主要】将我方1只拥有“天使型”/“大天使型”/“三大天使”特征的数码宝贝转换为活跃状态。若我方的场上存在“主天使兽”，则改为将我方所有拥有“天使型”/“大天使型”/“三大天使”特征的数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_unsuspend_angels(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGEL: CardDef = CardDef {
        number: "T-ANG",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static ARCH: CardDef = CardDef {
        number: "T-ARC",
        name: "Archmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ARCHANGEL],
        ..CardDef::EMPTY
    };
    // A non-Angel Digimon — never a target.
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DOMINIMON: CardDef = CardDef {
        number: "T-DOM",
        name: "ドミニモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::DOMINION],
        rule_traits: &["天使型"],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    // [Main] base: no Dominimon → unsuspend exactly 1 chosen Angel-family; the other stays suspended.
    #[test]
    fn main_unsuspends_one_angel_without_dominimon() {
        let reg = Registry::new(vec![&CARD, &ANGEL, &ARCH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-ANG", true));
        g.players[0].battle.push(inst(2, "T-ARC", true));
        g.players[0].hand = vec!["EX6-067".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the chosen Angel unsuspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the other stayed suspended"
        );
    }

    // [Main] with Dominimon: unsuspend ALL Angel-family (both the Angel and Dominimon itself), no pick.
    #[test]
    fn main_unsuspends_all_with_dominimon() {
        let reg = Registry::new(vec![&CARD, &ANGEL, &DOMINIMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-ANG", true));
        g.players[0].battle.push(inst(2, "T-DOM", true)); // Dominimon (Angel via rule_traits)
        g.players[0].battle.push(inst(3, "T-PL", true)); // non-Angel — NOT unsuspended
        g.players[0].hand = vec!["EX6-067".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // no pick expected in the "all" branch
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Angel unsuspended"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "Dominimon (Angel) unsuspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended,
            "non-Angel stays suspended"
        );
    }

    // [Security]: ＜Recovery +1＞ (deck top → security) then add this revealed card to hand.
    #[test]
    fn security_recovery_then_add_to_hand() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (security owner)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-FILL", false)); // p1 attacker
        g.players[0].security = vec!["EX6-067".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // Recovery added a deck card to security top; this revealed card went to hand (not trashed).
        assert!(
            c.players[0].hand.iter().any(|x| x == "EX6-067"),
            "the revealed card was added to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX6-067"),
            "not trashed (added to hand instead)"
        );
        assert!(c.players[0].hand.len() > before_hand);
        // Recovery pulled the deck top onto security.
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-FILL"),
            "Recovery placed a deck card on security"
        );
    }
}

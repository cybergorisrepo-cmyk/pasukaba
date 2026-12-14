//! Pasukaba UI text in English, Spanish, French, Portuguese (Brazil) and German.
//! Translations are first drafts; native-speaker review is welcome (see CONTRIBUTING.md).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Lang {
    #[default]
    En,
    Es,
    Fr,
    Pt,
    De,
}

impl Lang {
    pub const ALL: [Lang; 5] = [Lang::En, Lang::Es, Lang::Fr, Lang::Pt, Lang::De];
    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Es => "Español",
            Lang::Fr => "Français",
            Lang::Pt => "Português (Brasil)",
            Lang::De => "Deutsch",
        }
    }
    /// Picks the system language from the usual environment hints; English otherwise.
    pub fn detect() -> Lang {
        let v = std::env::var("LANG")
            .or_else(|_| std::env::var("LC_ALL"))
            .unwrap_or_default()
            .to_lowercase();
        Self::from_code(&v).unwrap_or_else(|| windows_ui_lang().unwrap_or(Lang::En))
    }
    fn from_code(v: &str) -> Option<Lang> {
        match v.get(..2)? {
            "es" => Some(Lang::Es),
            "fr" => Some(Lang::Fr),
            "pt" => Some(Lang::Pt),
            "de" => Some(Lang::De),
            "en" => Some(Lang::En),
            _ => None,
        }
    }
}

#[cfg(windows)]
fn windows_ui_lang() -> Option<Lang> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // Primary language id is the low 10 bits.
    match unsafe { GetUserDefaultUILanguage() } & 0x3ff {
        0x0a => Some(Lang::Es),
        0x0c => Some(Lang::Fr),
        0x16 => Some(Lang::Pt),
        0x07 => Some(Lang::De),
        0x09 => Some(Lang::En),
        _ => None,
    }
}
/// Mac apps opened from Finder get no LANG, so ask the system for the user's language.
#[cfg(target_os = "macos")]
fn windows_ui_lang() -> Option<Lang> {
    let out = std::process::Command::new("defaults")
        .args(["read", "-g", "AppleLocale"])
        .output()
        .ok()?;
    Lang::from_code(&String::from_utf8_lossy(&out.stdout).to_lowercase())
}
#[cfg(not(any(windows, target_os = "macos")))]
fn windows_ui_lang() -> Option<Lang> {
    None
}

macro_rules! strings {
    ($($key:ident => [$en:expr, $es:expr, $fr:expr, $pt:expr, $de:expr]),* $(,)?) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[derive(Clone, Copy, Debug)]
        pub enum S { $($key),* }
        pub fn t(lang: Lang, s: S) -> &'static str {
            match s { $(S::$key => match lang { Lang::En => $en, Lang::Es => $es, Lang::Fr => $fr, Lang::Pt => $pt, Lang::De => $de }),* }
        }
    };
}

strings! {
    Getting_ready => ["Getting Pasukaba ready…", "Preparando Pasukaba…", "Préparation de Pasukaba…", "Preparando o Pasukaba…", "Pasukaba wird vorbereitet…"],
    Tagline => ["Passport photos at home. Free, private, no subscriptions.", "Fotos de pasaporte en casa. Gratis, privado, sin suscripciones.", "Photos d'identité à la maison. Gratuit, privé, sans abonnement.", "Fotos de passaporte em casa. Grátis, privado, sem assinatura.", "Passfotos zu Hause. Kostenlos, privat, ohne Abo."],
    Settings => ["Settings", "Ajustes", "Réglages", "Ajustes", "Einstellungen"],
    Language => ["Language", "Idioma", "Langue", "Idioma", "Sprache"],
    Look => ["Look", "Apariencia", "Apparence", "Aparência", "Darstellung"],
    Look_system => ["Same as my computer", "Igual que mi equipo", "Comme mon ordinateur", "Igual ao computador", "Wie mein Computer"],
    Look_light => ["Light", "Claro", "Clair", "Claro", "Hell"],
    Look_dark => ["Dark", "Oscuro", "Sombre", "Escuro", "Dunkel"],
    Feedback => ["Send feedback", "Enviar comentarios", "Donner votre avis", "Enviar opinião", "Feedback senden"],
    Feedback_like => ["I like it", "Me gusta", "J'aime", "Gostei", "Gefällt mir"],
    Feedback_dislike => ["Something's wrong", "Algo no va bien", "Quelque chose ne va pas", "Algo está errado", "Etwas stimmt nicht"],
    Tips_menu => ["How to take a good photo", "Cómo tomar una buena foto", "Comment réussir la photo", "Como tirar uma boa foto", "So gelingt das Foto"],
    About => ["About Pasukaba", "Acerca de Pasukaba", "À propos de Pasukaba", "Sobre o Pasukaba", "Über Pasukaba"],
    Licenses => ["Open-source licenses", "Licencias de código abierto", "Licences open source", "Licenças de código aberto", "Open-Source-Lizenzen"],
    Doc_type => ["Photo for", "Foto para", "Photo pour", "Foto para", "Foto für"],
    Open_photo => ["Open a photo…", "Abrir una foto…", "Ouvrir une photo…", "Abrir uma foto…", "Foto öffnen…"],
    Drop_hint => ["or drag a photo into this window", "o arrastra una foto a esta ventana", "ou glissez une photo dans cette fenêtre", "ou arraste uma foto para esta janela", "oder ein Foto in dieses Fenster ziehen"],
    Drop_here => ["Drop your photo", "Suelta tu foto", "Déposez votre photo", "Solte sua foto", "Foto hier ablegen"],
    Privacy_note => ["Your photo never leaves this computer. No account, no upload, no watermark.", "Tu foto nunca sale de este equipo. Sin cuenta, sin subidas, sin marca de agua.", "Votre photo ne quitte jamais cet ordinateur. Pas de compte, pas d'envoi, pas de filigrane.", "Sua foto nunca sai deste computador. Sem conta, sem envio, sem marca d'água.", "Ihr Foto verlässt nie diesen Computer. Kein Konto, kein Upload, kein Wasserzeichen."],
    Tips_title => ["Tips for a photo that passes", "Consejos para una foto aceptada", "Conseils pour une photo acceptée", "Dicas para uma foto aprovada", "Tipps für ein Foto, das passt"],
    Tip_wall => ["Stand about 4 feet (1 m) in front of a plain white or off-white wall.", "Párate a 1 m de una pared lisa blanca o blanquecina.", "Placez-vous à 1 m d'un mur uni blanc ou blanc cassé.", "Fique a 1 m de uma parede lisa branca ou quase branca.", "Etwa 1 m vor einer schlichten weißen Wand stehen."],
    Tip_light => ["Face a window or soft light. No shadows on your face or the wall.", "Mira hacia una ventana o luz suave. Sin sombras en la cara ni en la pared.", "Face à une fenêtre ou une lumière douce. Aucune ombre sur le visage ni le mur.", "De frente para uma janela ou luz suave. Sem sombras no rosto ou na parede.", "Zum Fenster oder weichen Licht schauen. Keine Schatten auf Gesicht oder Wand."],
    Tip_camera => ["Ask someone to hold the camera at eye level, about 4 feet (1.2 m) away.", "Pide a alguien que sostenga la cámara a la altura de los ojos, a 1,2 m.", "Demandez à quelqu'un de tenir l'appareil à hauteur des yeux, à 1,2 m.", "Peça para alguém segurar a câmera na altura dos olhos, a 1,2 m.", "Jemand hält die Kamera auf Augenhöhe, etwa 1,2 m entfernt."],
    Tip_face => ["Look straight at the camera: neutral face, mouth closed, both eyes open.", "Mira de frente: cara neutra, boca cerrada, ojos abiertos.", "Regardez l'objectif : visage neutre, bouche fermée, yeux ouverts.", "Olhe para a câmera: rosto neutro, boca fechada, olhos abertos.", "Gerade in die Kamera: neutraler Blick, Mund zu, beide Augen offen."],
    Tip_glasses => ["Take off glasses and hats (religious or medical head coverings are fine).", "Quítate gafas y gorros (se permiten prendas religiosas o médicas).", "Retirez lunettes et chapeau (couvre-chefs religieux ou médicaux acceptés).", "Tire óculos e chapéu (coberturas religiosas ou médicas são aceitas).", "Brille und Mütze ab (religiöse oder medizinische Kopfbedeckung ist okay)."],
    Tip_filters => ["Turn off beauty mode and filters. Officials reject edited photos.", "Desactiva el modo belleza y los filtros. Rechazan fotos editadas.", "Désactivez filtres et mode beauté. Les photos retouchées sont refusées.", "Desligue filtros e modo beleza. Fotos editadas são recusadas.", "Beauty-Modus und Filter aus. Bearbeitete Fotos werden abgelehnt."],
    Tip_shoulders => ["Leave space above your head and show your shoulders.", "Deja espacio sobre la cabeza y que se vean los hombros.", "Laissez de l'espace au-dessus de la tête et montrez les épaules.", "Deixe espaço acima da cabeça e mostre os ombros.", "Platz über dem Kopf lassen, Schultern zeigen."],
    Tip_baby => ["Babies: lay them on a plain white sheet; no hands or toys in the photo.", "Bebés: acuéstalos sobre una sábana blanca; sin manos ni juguetes.", "Bébés : allongez-les sur un drap blanc uni ; ni mains ni jouets.", "Bebês: deite sobre um lençol branco liso; sem mãos ou brinquedos.", "Babys: auf ein weißes Laken legen; keine Hände oder Spielzeug im Bild."],
    Tip_recent => ["Use a photo taken in the last 6 months.", "Usa una foto de los últimos 6 meses.", "Utilisez une photo de moins de 6 mois.", "Use uma foto dos últimos 6 meses.", "Das Foto darf höchstens 6 Monate alt sein."],
    Finding_face => ["Finding your face…", "Buscando tu cara…", "Recherche du visage…", "Procurando seu rosto…", "Gesicht wird gesucht…"],
    Drag_help => ["Drag the blue dot to the very top of the hair and the green dot to the bottom of the chin.", "Arrastra el punto azul a lo más alto del pelo y el verde a la punta del mentón.", "Placez le point bleu tout en haut des cheveux et le vert sous le menton.", "Arraste o ponto azul para o topo do cabelo e o verde para a ponta do queixo.", "Den blauen Punkt ganz oben auf die Haare, den grünen unter das Kinn ziehen."],
    Top_of_head => ["Top of head", "Parte superior", "Haut de la tête", "Topo da cabeça", "Oberkopf"],
    Chin => ["Chin", "Mentón", "Menton", "Queixo", "Kinn"],
    Find_again => ["Find my face again", "Buscar mi cara otra vez", "Retrouver mon visage", "Procurar meu rosto de novo", "Gesicht neu suchen"],
    Your_photo => ["Your photo", "Tu foto", "Votre photo", "Sua foto", "Ihr Foto"],
    Result => ["Finished photo", "Foto terminada", "Photo finale", "Foto pronta", "Fertiges Foto"],
    Show_guides => ["Show size guides", "Mostrar guías", "Afficher les repères", "Mostrar guias", "Hilfslinien zeigen"],
    Checks_title => ["Photo check", "Revisión de la foto", "Vérification", "Verificação", "Foto-Check"],
    All_good => ["Looks good! Check the tips once more before you print.", "¡Se ve bien! Revisa los consejos antes de imprimir.", "Tout semble bon ! Relisez les conseils avant d'imprimer.", "Parece ótimo! Revise as dicas antes de imprimir.", "Sieht gut aus! Vor dem Drucken die Tipps noch einmal lesen."],
    C_face_found => ["Face found", "Cara encontrada", "Visage trouvé", "Rosto encontrado", "Gesicht gefunden"],
    C_no_face => ["We couldn't find a face. Place the dots by hand, or try a clearer photo.", "No encontramos una cara. Coloca los puntos a mano o prueba otra foto.", "Aucun visage trouvé. Placez les points à la main ou essayez une autre photo.", "Não achamos um rosto. Posicione os pontos à mão ou tente outra foto.", "Kein Gesicht gefunden. Punkte von Hand setzen oder ein klareres Foto nehmen."],
    C_more_people => ["More than one face found. Only one person may be in the photo.", "Hay más de una cara. Solo puede salir una persona.", "Plusieurs visages trouvés. Une seule personne doit figurer sur la photo.", "Mais de um rosto. Só uma pessoa pode aparecer.", "Mehr als ein Gesicht. Nur eine Person darf auf dem Foto sein."],
    C_cut_off => ["The photo doesn't reach the edges. Use one taken from farther back, with space above the head.", "La foto no llega a los bordes. Usa una tomada desde más lejos, con espacio sobre la cabeza.", "La photo n'atteint pas les bords. Prenez-la de plus loin, avec de l'espace au-dessus de la tête.", "A foto não chega às bordas. Tire de mais longe, com espaço acima da cabeça.", "Das Foto reicht nicht bis zum Rand. Aus größerem Abstand fotografieren, mit Platz über dem Kopf."],
    C_low_res => ["The photo is a bit small and may print soft. A sharper, bigger photo is better.", "La foto es algo pequeña y puede verse borrosa. Mejor una más grande y nítida.", "La photo est un peu petite et peut sembler floue. Préférez-en une plus grande et nette.", "A foto é pequena e pode sair borrada. Uma maior e mais nítida é melhor.", "Das Foto ist etwas klein und kann unscharf wirken. Besser ein größeres, schärferes."],
    C_very_low_res => ["The photo is too small for a sharp print. Please use the camera's full size photo.", "La foto es demasiado pequeña para imprimir nítida. Usa la foto a tamaño completo.", "La photo est trop petite pour une impression nette. Utilisez la photo en taille réelle.", "A foto é pequena demais para imprimir nítida. Use a foto em tamanho original.", "Das Foto ist zu klein für einen scharfen Druck. Bitte das Originalfoto verwenden."],
    C_tilted => ["Your head is tilted. Keep it straight when you take the photo.", "Tienes la cabeza inclinada. Mantenla recta al tomar la foto.", "La tête est penchée. Gardez-la droite pendant la photo.", "A cabeça está inclinada. Mantenha reta ao tirar a foto.", "Der Kopf ist geneigt. Beim Fotografieren gerade halten."],
    C_bg_color => ["The background doesn't look white. Stand in front of a plain white or off-white wall.", "El fondo no parece blanco. Ponte delante de una pared lisa blanca.", "Le fond ne semble pas blanc. Placez-vous devant un mur uni blanc.", "O fundo não parece branco. Fique diante de uma parede lisa branca.", "Der Hintergrund wirkt nicht weiß. Vor eine schlichte weiße Wand stellen."],
    C_bg_busy => ["The background looks busy or shadowed. Use a plain wall and step away from it.", "El fondo tiene objetos o sombras. Usa una pared lisa y aléjate un poco.", "Le fond est chargé ou ombré. Utilisez un mur uni et éloignez-vous-en.", "O fundo tem objetos ou sombras. Use uma parede lisa e afaste-se dela.", "Der Hintergrund ist unruhig oder hat Schatten. Schlichte Wand, etwas Abstand."],
    C_dark => ["Your face looks too dark. Add soft light from the front.", "La cara se ve muy oscura. Añade luz suave de frente.", "Le visage est trop sombre. Ajoutez une lumière douce de face.", "O rosto está escuro. Acrescente luz suave de frente.", "Das Gesicht ist zu dunkel. Weiches Licht von vorne."],
    C_bright => ["Your face looks overexposed. Use softer light.", "La cara se ve sobreexpuesta. Usa una luz más suave.", "Le visage est surexposé. Utilisez une lumière plus douce.", "O rosto está estourado. Use uma luz mais suave.", "Das Gesicht ist überbelichtet. Weicheres Licht verwenden."],
    C_uneven => ["One side of your face is darker. Face the light so there are no shadows.", "Un lado de la cara está más oscuro. Mira hacia la luz para evitar sombras.", "Un côté du visage est plus sombre. Tournez-vous vers la lumière.", "Um lado do rosto está mais escuro. Fique de frente para a luz.", "Eine Gesichtshälfte ist dunkler. Zum Licht drehen, damit keine Schatten entstehen."],
    C_blurry => ["The photo looks blurry. Hold still and tap to focus on the face.", "La foto se ve borrosa. Quédate quieto y enfoca la cara.", "La photo semble floue. Restez immobile et faites la mise au point sur le visage.", "A foto parece borrada. Fique parado e foque no rosto.", "Das Foto wirkt unscharf. Stillhalten und auf das Gesicht scharfstellen."],
    C_old => ["This photo looks older than 6 months. Most offices need a recent photo.", "Esta foto parece de hace más de 6 meses. Suelen pedir una reciente.", "Cette photo semble avoir plus de 6 mois. Une photo récente est demandée.", "Esta foto parece ter mais de 6 meses. Pedem uma foto recente.", "Dieses Foto scheint älter als 6 Monate. Meist ist ein aktuelles nötig."],
    Save_digital => ["Save photo for online forms", "Guardar foto para trámites en línea", "Enregistrer la photo pour un dossier en ligne", "Salvar foto para formulários online", "Foto für Online-Anträge speichern"],
    Save_digital_help => ["A JPEG at the size online applications ask for.", "Un JPEG del tamaño que piden los trámites en línea.", "Un JPEG au format demandé en ligne.", "Um JPEG no tamanho pedido online.", "Ein JPEG in der Größe, die Online-Anträge verlangen."],
    Print_title => ["Print", "Imprimir", "Imprimer", "Imprimir", "Drucken"],
    Paper => ["Paper", "Papel", "Papier", "Papel", "Papier"],
    Copies => ["Copies", "Copias", "Copies", "Cópias", "Kopien"],
    Save_pdf => ["Save print sheet (PDF)", "Guardar hoja (PDF)", "Enregistrer la planche (PDF)", "Salvar folha (PDF)", "Druckbogen speichern (PDF)"],
    Save_jpg => ["Save print sheet (JPEG)", "Guardar hoja (JPEG)", "Enregistrer la planche (JPEG)", "Salvar folha (JPEG)", "Druckbogen speichern (JPEG)"],
    Print_help => ["Print at 100% (\"Actual size\"), not \"Fit to page\". A 4 × 6 print costs about 40¢ at most drugstores.", "Imprime al 100% (\"Tamaño real\"), no \"Ajustar a la página\". Una copia 10 × 15 cuesta muy poco en una tienda de fotos.", "Imprimez à 100 % (« Taille réelle »), pas « Ajuster à la page ». Un tirage 10 × 15 coûte quelques centimes.", "Imprima em 100% (\"Tamanho real\"), não \"Ajustar à página\". Uma cópia 10 × 15 custa pouco em lojas de foto.", "Mit 100 % („Originalgröße“) drucken, nicht „An Seite anpassen“. Ein 10 × 15-Abzug kostet nur Cent."],
    Ruler_note => ["Print at 100% (Actual size). The top line must measure exactly 1 inch.", "Imprime al 100% (Tamaño real). La línea de 25 mm debe medir 25 mm.", "Imprimez à 100 % (Taille réelle). La ligne de 25 mm doit mesurer 25 mm.", "Imprima em 100% (Tamanho real). A linha de 25 mm deve medir 25 mm.", "Mit 100 % drucken (Originalgröße). Die 25-mm-Linie muss 25 mm messen."],
    Official_rules => ["Official photo rules", "Reglas oficiales", "Règles officielles", "Regras oficiais", "Offizielle Regeln"],
    Disclaimer => ["Pasukaba checks for common problems but can't promise your photo will be accepted. The passport or visa office decides. Always check the official rules.", "Pasukaba revisa problemas comunes pero no puede garantizar que acepten tu foto. Decide la oficina de pasaportes o visados. Revisa siempre las reglas oficiales.", "Pasukaba repère les problèmes courants mais ne peut pas garantir l'acceptation. C'est l'administration qui décide. Vérifiez toujours les règles officielles.", "O Pasukaba verifica problemas comuns, mas não garante a aceitação. Quem decide é o órgão emissor. Confira sempre as regras oficiais.", "Pasukaba prüft häufige Fehler, kann aber keine Annahme garantieren. Die Behörde entscheidet. Immer die offiziellen Regeln prüfen."],
    No_edit_note => ["Pasukaba only crops, sizes and straightens. It never changes your face or background, because edited photos are rejected.", "Pasukaba solo recorta, ajusta el tamaño y endereza. Nunca cambia tu cara ni el fondo, porque rechazan fotos editadas.", "Pasukaba recadre, dimensionne et redresse seulement. Il ne modifie jamais le visage ni le fond, car les photos retouchées sont refusées.", "O Pasukaba só recorta, dimensiona e endireita. Nunca altera o rosto ou o fundo, pois fotos editadas são recusadas.", "Pasukaba schneidet nur zu, skaliert und richtet aus. Gesicht und Hintergrund bleiben unverändert, denn bearbeitete Fotos werden abgelehnt."],
    Start_over => ["Use a different photo", "Usar otra foto", "Choisir une autre photo", "Usar outra foto", "Anderes Foto"],
    Saved => ["Saved", "Guardado", "Enregistré", "Salvo", "Gespeichert"],
    E_save => ["Couldn't save the file. Try another folder.", "No se pudo guardar. Prueba otra carpeta.", "Enregistrement impossible. Essayez un autre dossier.", "Não foi possível salvar. Tente outra pasta.", "Speichern nicht möglich. Anderen Ordner versuchen."],
    E_open => ["That file isn't a photo Pasukaba can open. Try a JPEG or PNG.", "Ese archivo no es una foto que Pasukaba pueda abrir. Prueba JPEG o PNG.", "Ce fichier n'est pas une photo lisible. Essayez un JPEG ou un PNG.", "Esse arquivo não é uma foto que o Pasukaba abre. Tente JPEG ou PNG.", "Diese Datei kann Pasukaba nicht öffnen. JPEG oder PNG versuchen."],
    E_small => ["That photo is too small to make a passport photo. Use the camera's original photo.", "Esa foto es demasiado pequeña. Usa la foto original de la cámara.", "Cette photo est trop petite. Utilisez la photo originale de l'appareil.", "Essa foto é pequena demais. Use a foto original da câmera.", "Dieses Foto ist zu klein. Das Originalfoto der Kamera verwenden."],
    Oops => ["Oops, Pasukaba hit a snag and needs to close. Nothing was sent anywhere. Details are in this log file:", "Uy, Pasukaba tuvo un problema y debe cerrarse. No se envió nada. Detalles en este archivo:", "Oups, Pasukaba a rencontré un souci et doit se fermer. Rien n'a été envoyé. Détails dans ce fichier :", "Ops, o Pasukaba teve um problema e precisa fechar. Nada foi enviado. Detalhes neste arquivo:", "Hoppla, Pasukaba muss wegen eines Fehlers schließen. Nichts wurde gesendet. Details in dieser Datei:"],
    About_text => ["Pasukaba makes passport, visa and ID photos at home, for free. It works offline and keeps your photos on your device.\n\nMade by KoolHippo LLC. Free and open source under the Apache License 2.0.\n\nPasukaba is not affiliated with any government. Passport offices decide whether a photo is accepted.", "Pasukaba hace fotos de pasaporte, visado e identificación en casa, gratis. Funciona sin conexión y tus fotos se quedan en tu dispositivo.\n\nHecho por KoolHippo LLC. Gratis y de código abierto bajo la licencia Apache 2.0.\n\nPasukaba no está vinculado a ningún gobierno. Las oficinas deciden si aceptan una foto.", "Pasukaba crée gratuitement des photos de passeport, visa et identité à la maison. Il fonctionne hors ligne et garde vos photos sur votre appareil.\n\nCréé par KoolHippo LLC. Gratuit et open source sous licence Apache 2.0.\n\nPasukaba n'est lié à aucun gouvernement. L'administration décide si une photo est acceptée.", "O Pasukaba faz fotos de passaporte, visto e documentos em casa, de graça. Funciona offline e suas fotos ficam no seu dispositivo.\n\nFeito pela KoolHippo LLC. Grátis e de código aberto sob a licença Apache 2.0.\n\nO Pasukaba não tem ligação com nenhum governo. Os órgãos decidem se aceitam a foto.", "Pasukaba macht kostenlos Pass-, Visa- und Ausweisfotos zu Hause. Es funktioniert offline und Ihre Fotos bleiben auf Ihrem Gerät.\n\nVon KoolHippo LLC. Kostenlos und Open Source unter der Apache-Lizenz 2.0.\n\nPasukaba ist mit keiner Behörde verbunden. Die Behörde entscheidet über die Annahme."],
}

/// Translated document names (sizes stay as they are).
pub fn spec_name(lang: Lang, id: &str, english: &'static str) -> String {
    let (passport, visa, other) = match lang {
        Lang::En => return english.to_string(),
        Lang::Es => ("pasaporte", "visado", "Otra foto de identificación"),
        Lang::Fr => ("passeport", "visa", "Autre photo d'identité"),
        Lang::Pt => ("passaporte", "visto", "Outra foto de documento"),
        Lang::De => ("Reisepass", "Visum", "Anderes Ausweisfoto"),
    };
    let size = english
        .find('(')
        .map(|i| english[i..].to_string())
        .unwrap_or_default();
    let country = match (lang, id.split('-').next().unwrap_or("")) {
        (Lang::Es, "us") => "EE. UU.",
        (Lang::Fr, "us") => "États-Unis",
        (Lang::Pt, "us") => "EUA",
        (Lang::De, "us") => "USA",
        (Lang::Es, "ca") | (Lang::Pt, "ca") => "Canadá",
        (Lang::Fr, "ca") => "Canada",
        (Lang::De, "ca") => "Kanada",
        (Lang::Es, "uk") => "Reino Unido",
        (Lang::Fr, "uk") => "Royaume-Uni",
        (Lang::Pt, "uk") => "Reino Unido",
        (Lang::De, "uk") => "Vereinigtes Königreich",
        (Lang::Es, "eu") | (Lang::Pt, "eu") => "UE / Schengen",
        (Lang::Fr, "eu") => "UE / Schengen",
        (Lang::De, "eu") => "EU / Schengen",
        (Lang::Es, "au") | (Lang::Pt, "au") => "Australia",
        (Lang::Fr, "au") => "Australie",
        (Lang::De, "au") => "Australien",
        (Lang::Es, "jp") | (Lang::Pt, "jp") => "Japón",
        (Lang::Fr, "jp") => "Japon",
        (Lang::De, "jp") => "Japan",
        (Lang::Es, "cn") => "China",
        (Lang::Fr, "cn") => "Chine",
        (Lang::Pt, "cn") => "China",
        (Lang::De, "cn") => "China",
        _ => return format!("{other} {size}"),
    };
    let what = if id.ends_with("visa") { visa } else { passport };
    if id.starts_with("eu") {
        return format!("{country} {size}");
    }
    match lang {
        Lang::De => format!("{what} {country} {size}"),
        _ => format!("{what} {country} {size}")
            .chars()
            .enumerate()
            .map(|(i, c)| if i == 0 { c.to_ascii_uppercase() } else { c })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_empty_strings() {
        for l in Lang::ALL {
            for s in [
                S::Getting_ready,
                S::About_text,
                S::Oops,
                S::C_cut_off,
                S::Disclaimer,
                S::Ruler_note,
            ] {
                assert!(!t(l, s).trim().is_empty());
            }
        }
    }
    #[test]
    fn detect_from_code() {
        assert_eq!(Lang::from_code("es_MX.UTF-8"), Some(Lang::Es));
        assert_eq!(Lang::from_code("xx"), None);
    }
    #[test]
    fn every_spec_has_a_name_in_every_language() {
        for l in Lang::ALL {
            for s in pasukaba_core::SPECS {
                let n = spec_name(l, s.id, s.name);
                assert!(n.contains('('), "{l:?} {} -> {n}", s.id);
            }
        }
        assert_eq!(
            spec_name(Lang::Es, "us-passport", "U.S. passport (2 × 2 in)"),
            "Pasaporte EE. UU. (2 × 2 in)"
        );
    }
}

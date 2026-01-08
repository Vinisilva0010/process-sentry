use sysinfo::{System, Process};

fn main() {
    println!("👁️  ZANVEXIS SHIELD - PROCESS SENTRY 👁️");
    println!("---------------------------------------");
    println!("Carregando dados do sistema... (pode levar 1 segundinho)");

    // 1. Inicia o sistema e carrega processos
    let mut sys = System::new_all();
    sys.refresh_all();

    println!("---------------------------------------");
    println!("🔍 [1] VARREDURA DE PROCESSOS SUSPEITOS");
    println!("(Procurando programas rodando de pastas temporárias ou sem origem conhecida)");
    println!("---------------------------------------");

    let mut found_suspicious = false;

    for (pid, process) in sys.processes() {
        // CORREÇÃO: Converte o nome do processo para String legível
        let proc_name = process.name().to_string_lossy();

        // Pega o caminho do executável (se existir)
        match process.exe() {
            Some(path) => {
                let path_string = path.to_string_lossy().to_lowercase();
                
                // Regra 1: Está rodando da pasta TEMP? (Clássico de virus dropper)
                if path_string.contains("temp") {
                    println!("    ⚠️  ALERTA [TEMP]: {} (PID: {})", proc_name, pid);
                    println!("       Caminho: {}", path_string);
                    found_suspicious = true;
                }
            },
            None => {
                // Regra 2: Processo sem caminho no disco
                let name_lower = proc_name.to_lowercase();
                
                // Filtra processos legítimos do Windows que não têm caminho
                if name_lower != "system idle process" 
                   && name_lower != "system" 
                   && name_lower != "registry" 
                   && name_lower != "secure system"
                   && name_lower != "memory compression"
                {
                    println!("    ❓ MISTÉRIO [Sem Disco]: {} (PID: {})", proc_name, pid);
                    found_suspicious = true;
                }
            }
        }
    }

    if !found_suspicious {
        println!("    ✅ Nenhum processo rodando da pasta TEMP encontrado.");
    }

    println!("\n---------------------------------------");
    println!("🔥 [2] TOP CONSUMO DE MEMÓRIA (Caça-Miners)");
    println!("(Se algo desconhecido estiver comendo muita RAM, investigue)");
    println!("---------------------------------------");

    // Vamos criar um vetor para ordenar por uso de memória
    let mut processes: Vec<(&sysinfo::Pid, &Process)> = sys.processes().into_iter().collect();
    
    // Ordena do maior uso para o menor
    processes.sort_by(|a, b| b.1.memory().cmp(&a.1.memory()));

    // Mostra os Top 10
    for (i, (pid, process)) in processes.iter().take(10).enumerate() {
        let memory_mb = process.memory() / 1024 / 1024; 
        // CORREÇÃO: Convertendo nome para string no print também
        println!("    {}. [{}] PID: {} -> {} MB", i + 1, process.name().to_string_lossy(), pid, memory_mb);
    }

    println!("\n---------------------------------------");
    println!("✅ Varredura concluída.");
    println!("Pressione Enter para sair...");
    let _ = std::io::stdin().read_line(&mut String::new());
}
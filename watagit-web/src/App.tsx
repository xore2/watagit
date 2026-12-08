import { FileText, GitCommit, Clock, User } from 'lucide-react';

const MOCK_DATA = {
  info: { name: "testrepo", head: "040137a", branch: "main", message: "first commit", time: 1796194329 },
  tree: [
    { path: "hello.txt", content: "hello watagit\n" },
    { path: "src/main.rs", content: "fn main() {\n    println!(\"Hello\");\n}\n" }
  ],
  commits: [
    {
      hash: "040137a22941822832b1c635ee7e1f62f7aa2adf",
      author: "Xore2 <arandomemail@mail.com>",
      time: 1796194329,
      message: "first commit",
      diff: "diff --git a/hello.txt b/hello.txt\nnew file mode 100644\nindex 0000000..cbdc7fb\n--- /dev/null\n+++ b/hello.txt\n@@ -0,0 +1 @@\n+hello watagit\n"
    },
    {
      hash: "b3f8c9d1e2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7",
      author: "Xore2 <arandomemail@mail.com>",
      time: 1796190000,
      message: "add src directory",
      diff: "diff --git a/src/main.rs b/src/main.rs\nnew file mode 100644\nindex 0000000..abc1234\n--- /dev/null\n+++ b/src/main.rs\n@@ -0,0 +1,3 @@\n+fn main() {\n+    println!(\"Hello\");\n+}\n"
    }
  ]
};

//m a very basic react app to display the data , ai generated rn
function App() {
  const data = MOCK_DATA; // later with my json

  return (
    <div className="min-h-screen bg-white text-gray-900 font-sans p-6 max-w-5xl mx-auto">
      
      {/* Header */}
      <header className="border-b pb-4 mb-6 flex items-center justify-between">
        <h1 className="text-xl font-bold">{data.info.name}</h1>
        <span className="text-sm text-gray-500 bg-gray-100 px-2 py-1 rounded">
          {data.info.branch} • {new Date(data.info.time * 1000).toLocaleDateString()}
        </span>
      </header>

      <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
        
        {/* Left: Files */}
        <aside className="md:col-span-1 border-r pr-4">
          <h2 className="font-semibold mb-3 flex items-center gap-2">
            <FileText size={16} /> Files
          </h2>
          <ul className="space-y-1 text-sm">
            {data.tree.map(f => (
              <li key={f.path} className="truncate hover:bg-gray-50 p-1 rounded cursor-pointer group relative">
                {f.path}
                <div className="hidden group-hover:block absolute left-full top-0 ml-2 z-10 w-64 bg-black text-white text-xs p-2 rounded shadow-lg whitespace-pre-wrap break-all">
                  {f.content.slice(0, 200)}{f.content.length > 200 ? '...' : ''}
                </div>
              </li>
            ))}
          </ul>
        </aside>

        {/* Right: History */}
        <main className="md:col-span-2 space-y-4">
          <h2 className="font-semibold mb-3 flex items-center gap-2">
            <GitCommit size={16} /> Recent Commits
          </h2>
          
          {data.commits.map(c => (
            <article key={c.hash} className="border rounded p-4 hover:border-blue-300 transition-colors">
              <div className="flex justify-between items-start mb-2">
                <h3 className="font-medium">{c.message}</h3>
                <code className="text-xs bg-gray-100 px-1.5 py-0.5 rounded text-gray-600">
                  {c.hash.substring(0, 7)}
                </code>
              </div>
              
              <div className="flex items-center gap-4 text-xs text-gray-500 mb-3">
                <span className="flex items-center gap-1"><User size={12}/> {c.author.split('<')[0].trim()}</span>
                <span className="flex items-center gap-1"><Clock size={12}/> {new Date(c.time * 1000).toLocaleString()}</span>
              </div>

              <details className="group">
                <summary className="cursor-pointer text-sm text-blue-600 select-none list-none flex items-center gap-1">
                  <span className="group-open:hidden">Show Diff</span>
                  <span className="hidden group-open:inline">Hide Diff</span>
                </summary>
                
                <pre className="mt-3 p-3 bg-gray-900 text-gray-100 text-xs overflow-x-auto rounded leading-relaxed">
                  <code dangerouslySetInnerHTML={{ 
                    __html: c.diff.split('\n').map(line => {
                      let cls = 'text-gray-300';
                      if (line.startsWith('+')) cls = 'text-green-400';
                      else if (line.startsWith('-')) cls = 'text-red-400';
                      else if (line.startsWith('@@')) cls = 'text-blue-400';
                      
                      const safe = line.replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;');
                      return `<span class="${cls}">${safe}</span>`;
                    }).join('\n')
                  }} />
                </pre>
              </details>
            </article>
          ))}
        </main>
      </div>
    </div>
  );
}

export default App;
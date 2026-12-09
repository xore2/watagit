import { useEffect, useState } from 'react';
import { useParams, Link } from 'react-router-dom';
import { FileText, GitCommit, Clock, User, ArrowLeft } from 'lucide-react';

// Define types matching your Rust JSON structure
interface RepoData {
  info: { name: string; head: string; branch: string; message: string; time: number };
  tree: { path: string; content: string }[];
  commits: { hash: string; author: string; time: number; message: string; diff: string }[];
}

function App() {
  const { name } = useParams<{ name: string }>(); // Get repo name from URL
  const [data, setData] = useState<RepoData | null>(null);
  const [error, setError] = useState<string>('');

  useEffect(() => {
    if (!name) return;

    fetch(`/api/${name}.json`)
      .then(res => {
        if (!res.ok) throw new Error(`HTTP error! status: ${res.status}`);
        return res.json();
      })
      .then(setData)
      .catch(e => setError(e.message));
  }, [name]); // Re-fetch when name changes

  if (error) return <div className="p-8 text-red-500">Error: {error}</div>;
  if (!data) return <div className="p-8 text-gray-500">Loading...</div>;

  return (
    <div className="min-h-screen bg-white text-gray-900 font-sans p-6 max-w-5xl mx-auto">
      
      {/* Back Link */}
      <Link 
        to="/" 
        className="inline-flex items-center gap-1 text-sm text-blue-600 hover:underline mb-4"
      >
        <ArrowLeft size={14} /> All Repositories
      </Link>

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
                {/* Tooltip preview on hover */}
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

              {/* Diff Viewer */}
              <details className="group">
                <summary className="cursor-pointer text-sm text-blue-600 select-none list-none flex items-center gap-1">
                  <span className="group-open:hidden">Show Diff</span>
                  <span className="hidden group-open:inline">Hide Diff</span>
                </summary>
                
                <pre className="mt-3 p-3 bg-gray-900 text-gray-100 text-xs overflow-x-auto rounded leading-relaxed font-mono">
                  <code dangerouslySetInnerHTML={{ 
                    __html: c.diff.split('\n').map(line => {
                      let cls = 'text-gray-400';
                      if (line.startsWith('+')) cls = 'text-green-400';
                      else if (line.startsWith('-')) cls = 'text-red-400';
                      else if (line.startsWith('@@')) cls = 'text-blue-400';
                      
                      // Escape HTML entities to prevent XSS
                      const safe = line.replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;');
                      return `<span class="${cls}">${safe}</span>`;
                    }).join('<br>')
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